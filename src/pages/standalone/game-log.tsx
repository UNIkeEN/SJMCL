import {
  Box,
  Button,
  Text as ChakraText,
  Flex,
  IconButton,
  Input,
  Spacer,
  Tooltip,
  useColorModeValue,
} from "@chakra-ui/react";
import { appLogDir, join } from "@tauri-apps/api/path";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import {
  MouseEvent,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { LuChevronsDown, LuFileInput, LuTrash } from "react-icons/lu";
import {
  AutoSizer,
  CellMeasurer,
  CellMeasurerCache,
  List,
  ListRowRenderer,
} from "react-virtualized";
import "react-virtualized/styles.css";
import Empty from "@/components/common/empty";
import { useLauncherConfig } from "@/contexts/config";
import { LaunchService } from "@/services/launch";
import styles from "@/styles/game-log.module.css";
import { clamp } from "@/utils/math";
import { parseIdFromWindowLabel } from "@/utils/window";

type LogLevel = "FATAL" | "ERROR" | "WARN" | "INFO" | "DEBUG";
type LogEntry = { text: string; level: LogLevel };
type LogSelectionRange = { start: number; end: number };
type LogSelectionState = {
  range: LogSelectionRange | null;
  selecting: boolean;
};

const LOG_LEVEL_REGEX =
  /\[\d{2}:\d{2}:\d{2}]\s+\[.*?\/(INFO|WARN|ERROR|DEBUG|FATAL)]/i;
const LOG_ERROR_REGEX = /exception|error|invalid|failed|错误/i;

const classifyLogLine = (line: string, lastLevel: LogLevel): LogLevel => {
  const match = line.match(LOG_LEVEL_REGEX);
  if (match) {
    return match[1].toUpperCase() as LogLevel;
  }

  if (
    !(
      /^\s+at /.test(line) ||
      /^\s+Caused by:/.test(line) ||
      /^\s+/.test(line)
    ) &&
    LOG_ERROR_REGEX.test(line)
  ) {
    return "ERROR";
  }

  return lastLevel;
};

const appendLogEntries = (
  target: LogEntry[],
  lines: string[],
  lastLevel: LogLevel
): LogLevel => {
  for (const line of lines) {
    lastLevel = classifyLogLine(line, lastLevel);
    target.push({ text: line, level: lastLevel });
  }
  return lastLevel;
};

const emptyLogCounts = (): Record<LogLevel, number> => ({
  FATAL: 0,
  ERROR: 0,
  WARN: 0,
  INFO: 0,
  DEBUG: 0,
});

const countLogEntries = (entries: LogEntry[]): Record<LogLevel, number> => {
  const counts = emptyLogCounts();
  for (const entry of entries) {
    counts[entry.level]++;
  }
  return counts;
};

const GameLogPage: React.FC = () => {
  const { t } = useTranslation();
  const { config } = useLauncherConfig();
  const primaryColor = config.appearance.theme.primaryColor;
  const logFontFamily = config.appearance.font.logFontFamily;

  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [logCounts, setLogCounts] =
    useState<Record<LogLevel, number>>(emptyLogCounts);
  const [searchInput, setSearchInput] = useState<string>("");
  const [searchTerm, setSearchTerm] = useState<string>("");
  const [filterStates, setFilterStates] = useState<{ [key: string]: boolean }>({
    FATAL: true,
    ERROR: true,
    WARN: true,
    INFO: true,
    DEBUG: true,
  });
  const [isScrolledToBottom, setIsScrolledToBottom] = useState(true);

  const launchingIdRef = useRef<number | null>(null);
  const listRef = useRef<List>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const userScrolledRef = useRef(false);
  const lastLevelRef = useRef<LogLevel>("INFO");
  const pendingLogsRef = useRef<string[]>([]);
  const flushTimerRef = useRef<number | null>(null);
  const cacheRef = useRef(
    new CellMeasurerCache({
      fixedWidth: true,
      defaultHeight: 20,
    })
  );

  const logSelectionStateRef = useRef<LogSelectionState>({
    range: null,
    selecting: false,
  });

  const flushPendingLogs = useCallback(() => {
    if (flushTimerRef.current !== null) {
      window.clearTimeout(flushTimerRef.current);
      flushTimerRef.current = null;
    }

    const lines = pendingLogsRef.current;
    if (lines.length === 0) return;
    pendingLogsRef.current = [];

    const entries: LogEntry[] = [];
    lastLevelRef.current = appendLogEntries(
      entries,
      lines,
      lastLevelRef.current
    );

    setLogs((prevLogs) => prevLogs.concat(entries));
    setLogCounts((prevCounts) => {
      const counts = { ...prevCounts };
      for (const entry of entries) {
        counts[entry.level]++;
      }
      return counts;
    });
  }, []);

  const scheduleFlush = useCallback(() => {
    // Coalesce bursts into one state update. The delay is far below one frame,
    // so streaming logs still feel immediate.
    if (flushTimerRef.current !== null) return;
    flushTimerRef.current = window.setTimeout(flushPendingLogs, 30);
  }, [flushPendingLogs]);

  useEffect(() => {
    (async () => {
      launchingIdRef.current = parseIdFromWindowLabel(
        getCurrentWebviewWindow().label
      );
      const launchingId = launchingIdRef.current;
      if (!launchingId) return;

      const res = await LaunchService.retrieveGameLog(launchingId);
      if (res.status === "success" && Array.isArray(res.data)) {
        const entries: LogEntry[] = [];
        lastLevelRef.current = appendLogEntries(entries, res.data, "INFO");
        // Lines that arrived while the file was being read are already part of the
        // file snapshot; drop them to avoid duplicates.
        pendingLogsRef.current = [];
        setLogs(entries);
        setLogCounts(countLogEntries(entries));
      }
    })();
  }, []);

  // ------- Live log stream and auto scroll -------

  useEffect(() => {
    const unlisten = LaunchService.onGameProcessOutput((payload) => {
      const lines = typeof payload === "string" ? [payload] : payload;
      if (lines.length === 0) return;
      pendingLogsRef.current.push(...lines);
      scheduleFlush();
    });
    return () => {
      unlisten();
      if (flushTimerRef.current !== null) {
        window.clearTimeout(flushTimerRef.current);
        flushTimerRef.current = null;
      }
    };
  }, [scheduleFlush]);

  // Debounce the search input so keystrokes do not rescan the whole log.
  useEffect(() => {
    const timer = window.setTimeout(() => setSearchTerm(searchInput), 250);
    return () => window.clearTimeout(timer);
  }, [searchInput]);

  useEffect(() => {
    if (userScrolledRef.current) return;

    requestAnimationFrame(() => {
      listRef.current?.scrollToRow(logs.length - 1);
    });
  }, [logs.length]);

  // ------- Log level styling, parsing and filtering -------

  const logLevelMap: Record<
    LogLevel,
    { colorScheme: string; textColor: string }
  > = {
    FATAL: { colorScheme: "red", textColor: "red.500" },
    ERROR: { colorScheme: "orange", textColor: "orange.500" },
    WARN: { colorScheme: "yellow", textColor: "yellow.500" },
    INFO: {
      colorScheme: "gray",
      textColor: useColorModeValue("gray.600", "gray.300"),
    },
    DEBUG: {
      colorScheme: "blue",
      textColor: useColorModeValue("blue.600", "blue.300"),
    },
  };

  const filteredLogs = useMemo(() => {
    const term = searchTerm.trim().toLowerCase();
    const hasHiddenLevel = Object.values(filterStates).some(
      (enabled) => !enabled
    );

    if (term === "" && !hasHiddenLevel) {
      return logs;
    }

    return logs.filter(
      (entry) =>
        filterStates[entry.level] &&
        (term === "" || entry.text.toLowerCase().includes(term))
    );
  }, [logs, filterStates, searchTerm]);

  // ------- Custom multi-row selection and copy handler (to fix issue#1462) -------

  const resetLogSelection = () => {
    logSelectionStateRef.current = {
      range: null,
      selecting: false,
    };
  };

  const handleLogMouseDown = (
    index: number,
    event: MouseEvent<HTMLDivElement>
  ) => {
    if (event.button !== 0) return;

    logSelectionStateRef.current = {
      range: { start: index, end: index },
      selecting: true,
    };
  };

  const handleLogMouseEnter = (index: number) => {
    const selectionState = logSelectionStateRef.current;
    if (!selectionState.selecting || !selectionState.range) return;

    selectionState.range.end = index;
  };

  const isTextInputTarget = (target: EventTarget | null) => {
    return (
      target instanceof HTMLInputElement ||
      target instanceof HTMLTextAreaElement ||
      (target instanceof HTMLElement && target.isContentEditable)
    );
  };

  useEffect(() => {
    const handleMouseUp = () => {
      logSelectionStateRef.current.selecting = false;
    };

    const handleKeyDown = (event: KeyboardEvent) => {
      const key = event.key.toLowerCase();
      if (
        (config.basicInfo.osType === "macos" &&
          (key !== "a" || !event.metaKey || event.ctrlKey || event.altKey)) ||
        (config.basicInfo.osType !== "macos" &&
          (key !== "a" || !event.ctrlKey || event.metaKey || event.altKey))
      ) {
        return;
      }

      const target = event.target;
      if (isTextInputTarget(target)) return;
      const targetNode = target instanceof Node ? target : null;

      if (
        !containerRef.current?.contains(targetNode) &&
        targetNode !== document.body
      ) {
        return;
      }

      event.preventDefault();
    };

    const handleCopy = (event: ClipboardEvent) => {
      const selection = window.getSelection();
      const { range } = logSelectionStateRef.current;
      const selectedText = selection?.toString() ?? "";

      if (!range || selectedText.length === 0 || range.start === range.end) {
        return;
      }

      const start = clamp(
        Math.min(range.start, range.end),
        0,
        filteredLogs.length - 1
      );
      const end = clamp(
        Math.max(range.start, range.end),
        0,
        filteredLogs.length - 1
      );

      if (start > end) return;

      const text = filteredLogs
        .slice(start, end + 1)
        .map(({ text }) => text)
        .join("\n");
      if (text.length === 0) return;

      event.clipboardData?.setData("text/plain", text);
      event.preventDefault();
    };

    window.addEventListener("mouseup", handleMouseUp);
    window.addEventListener("keydown", handleKeyDown);
    document.addEventListener("copy", handleCopy);

    return () => {
      window.removeEventListener("mouseup", handleMouseUp);
      window.removeEventListener("keydown", handleKeyDown);
      document.removeEventListener("copy", handleCopy);
    };
  }, [config.basicInfo.osType, filteredLogs]);

  useEffect(() => {
    resetLogSelection();
    cacheRef.current.clearAll();
    listRef.current?.recomputeRowHeights();
  }, [filterStates, searchTerm]);

  // --------------------------------------------------

  const clearLogs = () => {
    pendingLogsRef.current = [];
    if (flushTimerRef.current !== null) {
      window.clearTimeout(flushTimerRef.current);
      flushTimerRef.current = null;
    }
    lastLevelRef.current = "INFO";
    setLogs([]);
    setLogCounts(emptyLogCounts());
    cacheRef.current.clearAll();
  };

  const revealRawLogFile = async () => {
    if (!launchingIdRef.current) return;

    const baseDir = await appLogDir();
    const logFilePath = await join(
      baseDir,
      "game",
      `game_log_${launchingIdRef.current}.log`
    );

    await revealItemInDir(logFilePath);
  };

  const rowRenderer: ListRowRenderer = ({ key, index, style, parent }) => {
    const { text, level } = filteredLogs[index];

    return (
      <CellMeasurer
        key={key}
        cache={cacheRef.current}
        parent={parent}
        rowIndex={index}
        columnIndex={0}
      >
        <div
          data-log-index={index}
          style={style}
          onMouseDown={(event) => handleLogMouseDown(index, event)}
          onMouseEnter={() => handleLogMouseEnter(index)}
        >
          <ChakraText
            className={styles["log-text"]}
            style={
              logFontFamily !== "%built-in"
                ? { fontFamily: logFontFamily }
                : undefined
            }
            color={logLevelMap[level].textColor}
            fontWeight={!["INFO", "DEBUG"].includes(level) ? 600 : 400}
            whiteSpace="pre-wrap"
            wordBreak="break-word"
            lineHeight="1.4"
            userSelect={"text"}
          >
            {text}
          </ChakraText>
        </div>
      </CellMeasurer>
    );
  };

  const levels = Object.keys(logLevelMap) as LogLevel[];

  return (
    <Box
      ref={containerRef}
      p={4}
      h="100%"
      display="flex"
      flexDirection="column"
    >
      <Flex alignItems="center" mb={4}>
        <Input
          type="text"
          placeholder={t("GameLogPage.placeholder")}
          value={searchInput}
          onChange={(e) => setSearchInput(e.target.value)}
          size="sm"
          w="200px"
          mr={4}
          focusBorderColor={`${primaryColor}.500`}
        />
        <Spacer />

        {levels.map((level) => (
          <Button
            key={level}
            size="xs"
            variant={filterStates[level] ? "solid" : "outline"}
            onClick={() =>
              setFilterStates({
                ...filterStates,
                [level]: !filterStates[level],
              })
            }
            mr={2}
            colorScheme={logLevelMap[level].colorScheme}
          >
            {level} ({logCounts[level] || 0})
          </Button>
        ))}
        <Tooltip label={t("GameLogPage.revealRawLog")} placement="bottom">
          <IconButton
            icon={<LuFileInput />}
            aria-label={t("GameLogPage.revealRawLog")}
            variant="ghost"
            size="sm"
            colorScheme="gray"
            onClick={revealRawLogFile}
          />
        </Tooltip>
        <Tooltip label={t("GameLogPage.clearLogs")} placement="bottom">
          <IconButton
            icon={<LuTrash />}
            aria-label={t("GameLogPage.clearLogs")}
            variant="ghost"
            size="sm"
            colorScheme="gray"
            onClick={clearLogs}
          />
        </Tooltip>
      </Flex>

      <Box flex="1" borderWidth="1px" borderRadius="md" position="relative">
        {filteredLogs.length === 0 ? (
          <Empty withIcon={false} />
        ) : (
          <AutoSizer>
            {({ width, height }) => (
              <List
                ref={listRef}
                width={width}
                height={height}
                rowCount={filteredLogs.length}
                deferredMeasurementCache={cacheRef.current}
                rowHeight={cacheRef.current.rowHeight}
                rowRenderer={rowRenderer}
                onScroll={({ clientHeight, scrollHeight, scrollTop }) => {
                  const atBottom = scrollHeight - scrollTop - clientHeight < 2;
                  setIsScrolledToBottom(atBottom);
                  userScrolledRef.current = !atBottom;
                }}
              />
            )}
          </AutoSizer>
        )}

        {!isScrolledToBottom && (
          <Button
            position="absolute"
            bottom={7}
            right={7}
            size="sm"
            variant="subtle"
            boxShadow="md"
            leftIcon={<LuChevronsDown />}
            onClick={() => {
              if (userScrolledRef.current) {
                userScrolledRef.current = false;
              }
              listRef.current?.scrollToRow(filteredLogs.length - 1);
            }}
          >
            {t("GameLogPage.scrollToBottom")}
          </Button>
        )}
      </Box>
    </Box>
  );
};

export default GameLogPage;
