import { ChakraProvider } from "@chakra-ui/react";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import ResourceDownloader from "@/components/resource-downloader";
import { OtherResourceType } from "@/enums/resource";
import { InstanceSummary } from "@/models/instance/misc";
import { GameClientResourceInfo } from "@/models/resource";

const { fetchResourceListByNameMock, getGameVersionListMock, toastMock } =
  vi.hoisted(() => ({
    fetchResourceListByNameMock: vi.fn(),
    getGameVersionListMock: vi.fn(),
    toastMock: vi.fn(),
  }));

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}));

vi.mock("@/contexts/config", () => ({
  useLauncherConfig: () => ({
    config: {
      appearance: { theme: { primaryColor: "blue" } },
      general: { general: { language: "zh-Hans" }, functionality: {} },
    },
    update: vi.fn(),
  }),
}));

vi.mock("@/contexts/global-data", () => ({
  useGlobalData: () => ({ getGameVersionList: getGameVersionListMock }),
}));

vi.mock("@/contexts/toast", () => ({
  useToast: () => toastMock,
}));

vi.mock("@/contexts/shared-modal", () => ({
  useSharedModals: () => ({
    openSharedModal: vi.fn(),
    closeSharedModal: vi.fn(),
    modalStates: [],
  }),
}));

vi.mock("@/services/resource", () => ({
  ResourceService: {
    fetchResourceListByName: fetchResourceListByNameMock,
  },
}));

const curInstance = {
  id: "test-instance",
  version: "1.21.4",
  majorVersion: "1.21",
  modLoader: { loaderType: "fabric", version: "" },
} as unknown as InstanceSummary;

const ALL_LABEL = "ResourceDownloader.versionList.All";
const VERSION_LABEL = "ResourceDownloader.label.gameVer";

function makeVersion(id: string): GameClientResourceInfo {
  return {
    id,
    gameType: "release",
    releaseTime: "2026-01-01T00:00:00Z",
    url: `https://example.com/${id}.json`,
  };
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((res) => {
    resolve = res;
  });
  return { promise, resolve };
}

function renderDownloader() {
  return render(
    <ChakraProvider>
      <ResourceDownloader
        resourceType={OtherResourceType.Mod}
        curInstance={curInstance}
        displayInModal={false}
      />
    </ChakraProvider>
  );
}

function getVersionTrigger(): HTMLButtonElement {
  const label = screen.getByText(VERSION_LABEL);
  const button = label.parentElement?.querySelector("button");
  if (!button) throw new Error("game version trigger not found");
  return button as HTMLButtonElement;
}

function openVersionMenu() {
  fireEvent.click(getVersionTrigger());
}

describe("ResourceDownloader game version list", () => {
  beforeEach(() => {
    getGameVersionListMock.mockReset();
    fetchResourceListByNameMock.mockReset().mockResolvedValue({
      status: "success",
      message: "",
      data: { list: [], total: 0 },
    });
  });

  it("shows All and a loader until the version list resolves", async () => {
    const request = deferred<GameClientResourceInfo[] | undefined>();
    getGameVersionListMock.mockReturnValueOnce(request.promise);
    renderDownloader();

    openVersionMenu();
    await screen.findByRole("menuitemradio", { name: ALL_LABEL });

    expect(screen.getAllByRole("menuitemradio")).toHaveLength(2);
    expect(screen.queryByRole("menuitemradio", { name: "1.21.4" })).toBeNull();

    request.resolve([makeVersion("1.21.4"), makeVersion("1.21.3")]);
    await act(async () => {});

    await screen.findByRole("menuitemradio", { name: "1.21.4" });
    expect(screen.getAllByRole("menuitemradio")).toHaveLength(3);
    expect(getVersionTrigger().textContent).toBe("1.21.4");
  });

  it("keeps All selected when the user picks it while loading", async () => {
    const request = deferred<GameClientResourceInfo[] | undefined>();
    getGameVersionListMock.mockReturnValueOnce(request.promise);
    renderDownloader();

    openVersionMenu();
    fireEvent.click(
      await screen.findByRole("menuitemradio", { name: ALL_LABEL })
    );

    request.resolve([makeVersion("1.21.4")]);
    await act(async () => {});

    openVersionMenu();
    await screen.findByRole("menuitemradio", { name: "1.21.4" });
    expect(getVersionTrigger().textContent).toBe(ALL_LABEL);
  });

  it("applies a version selected after the list has loaded", async () => {
    getGameVersionListMock.mockResolvedValue([
      makeVersion("1.21.4"),
      makeVersion("1.21.3"),
    ]);
    renderDownloader();

    await waitFor(() =>
      expect(getGameVersionListMock).toHaveBeenCalledTimes(1)
    );
    await waitFor(() => expect(getVersionTrigger().textContent).toBe("1.21.4"));

    openVersionMenu();
    fireEvent.click(
      await screen.findByRole("menuitemradio", { name: "1.21.3" })
    );

    expect(getVersionTrigger().textContent).toBe("1.21.3");
  });

  it("retries a failed load when the menu is reopened", async () => {
    const firstRequest = deferred<GameClientResourceInfo[] | undefined>();
    const secondRequest = deferred<GameClientResourceInfo[] | undefined>();
    getGameVersionListMock
      .mockReturnValueOnce(firstRequest.promise)
      .mockReturnValueOnce(secondRequest.promise);
    renderDownloader();

    await waitFor(() =>
      expect(getGameVersionListMock).toHaveBeenCalledTimes(1)
    );

    firstRequest.resolve(undefined);
    await act(async () => {});

    openVersionMenu();

    await waitFor(() =>
      expect(getGameVersionListMock).toHaveBeenCalledTimes(2)
    );
    expect(getGameVersionListMock).toHaveBeenLastCalledWith(true);
    expect(screen.getAllByRole("menuitemradio")).toHaveLength(2);

    secondRequest.resolve([makeVersion("1.21.4")]);
    await act(async () => {});

    await screen.findByRole("menuitemradio", { name: "1.21.4" });
    expect(getVersionTrigger().textContent).toBe("1.21.4");
  });
});
