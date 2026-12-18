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

// Longest prefix of `pending` that is also a suffix of `snapshot`. Lines that
// arrived while the log snapshot was being read may already be included in it;
// only the trailing new lines should be appended.
const findSequenceOverlap = (snapshot: string[], pending: string[]): number => {
  if (snapshot.length === 0 || pending.length === 0) return 0;

  const prefix = new Array<number>(pending.length).fill(0);
  for (let i = 1, matched = 0; i < pending.length; ) {
    if (pending[i] === pending[matched]) {
      prefix[i++] = ++matched;
    } else if (matched > 0) {
      matched = prefix[matched - 1];
    } else {
      prefix[i++] = 0;
    }
  }

  let matched = 0;
  for (const line of snapshot) {
    while (
      matched > 0 &&
      (matched === pending.length || line !== pending[matched])
    ) {
      matched = prefix[matched - 1];
    }
    if (matched < pending.length && line === pending[matched]) {
      matched++;
    }
  }
  return matched;
};

const GameLogPage: React.FC = () => {
  const { t } = useTranslation();
  const { config } = useLauncherConfig();
  const primaryColor = config.appearance.theme.primaryColor;
  const logFontFamily = config.appearance.font.logFontFamily;

  const logsRef = useRef<LogEntry[]>([]);
  const [logVersion, setLogVersion] = useState(0);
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
  const snapshotReadyRef = useRef(false);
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

    // Mutate the retained history in place and bump a version counter so each
    // batch is O(new entries) instead of copying the entire accumulated log.
    logsRef.current.push(...entries);
    setLogVersion((version) => version + 1);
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
    let cancelled = false;
    (async () => {
      launchingIdRef.current = parseIdFromWindowLabel(
        getCurrentWebviewWindow().label
      );
      const launchingId = launchingIdRef.current;
      if (!launchingId) {
        snapshotReadyRef.current = true;
        return;
      }

      const res = await LaunchService.retrieveGameLog(launchingId);
      if (cancelled) return;

      if (res.status === "success" && Array.isArray(res.data)) {
        // Live lines may have arrived while the file snapshot was in flight.
        // Lines already included in the snapshot are its suffix; append only
        // the remaining trailing lines to avoid both dropping and duplicating.
        const pending = pendingLogsRef.current;
        const overlap = findSequenceOverlap(res.data, pending);
        const mergedLines = res.data.concat(pending.slice(overlap));
        pendingLogsRef.current = [];

        const entries: LogEntry[] = [];
        lastLevelRef.current = appendLogEntries(entries, mergedLines, "INFO");
        logsRef.current = entries;
        setLogVersion((version) => version + 1);
        setLogCounts(countLogEntries(entries));
        snapshotReadyRef.current = true;
      } else {
        // Snapshot failed but live lines are still valid; flush them below.
        snapshotReadyRef.current = true;
      }
      if (pendingLogsRef.current.length > 0) {
        scheduleFlush();
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [scheduleFlush]);

  // ------- Live log stream and auto scroll -------

  useEffect(() => {
    const unlisten = LaunchService.onGameProcessOutput((payload) => {
      const lines = typeof payload === "string" ? [payload] : payload;
      if (lines.length === 0) return;
      pendingLogsRef.current.push(...lines);
      // Hold output until the initial file snapshot is reconciled so the
      // snapshot cannot overwrite lines that arrived while it was in flight.
      if (snapshotReadyRef.current) scheduleFlush();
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
      listRef.current?.scrollToRow(logsRef.current.length - 1);
    });
  }, [logVersion]);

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
    void logVersion;
    const logs = logsRef.current;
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
  }, [logVersion, filterStates, searchTerm]);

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
    logsRef.current = [];
    setLogVersion((version) => version + 1);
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
