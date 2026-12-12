import { act, renderHook } from "@testing-library/react";
import { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import {
  GlobalDataContextProvider,
  useGlobalData,
} from "@/contexts/global-data";
import { GameClientResourceInfo } from "@/models/resource";

const { fetchGameVersionListMock } = vi.hoisted(() => ({
  fetchGameVersionListMock: vi.fn(),
}));

vi.mock("@/services/resource", () => ({
  ResourceService: {
    fetchGameVersionList: fetchGameVersionListMock,
  },
}));

vi.mock("@/contexts/config", () => ({
  useLauncherConfig: () => ({
    config: {
      states: {
        shared: {
          selectedPlayerId: undefined,
          selectedInstanceId: undefined,
        },
      },
    },
  }),
}));

vi.mock("@/contexts/toast", () => ({
  useToast: () => vi.fn(),
}));

const wrapper = ({ children }: { children: ReactNode }) => (
  <GlobalDataContextProvider>{children}</GlobalDataContextProvider>
);

const versions: GameClientResourceInfo[] = [
  {
    id: "1.21.4",
    gameType: "release",
    releaseTime: "2026-01-01T00:00:00Z",
    url: "https://example.com/1.21.4.json",
  },
];

describe("GlobalDataContextProvider game version cache", () => {
  it("does not cache a failed fetch and retries on the next call", async () => {
    fetchGameVersionListMock
      .mockReset()
      .mockResolvedValueOnce({
        status: "error",
        message: "获取资源列表失败",
        details: "无法连接到服务器",
        raw_error: "NETWORK_ERROR",
      })
      .mockResolvedValueOnce({
        status: "success",
        message: "",
        data: versions,
      });

    const { result } = renderHook(() => useGlobalData(), { wrapper });

    let firstResult: unknown;
    await act(async () => {
      firstResult = await result.current.getGameVersionList();
    });
    expect(firstResult).toBeUndefined();
    expect(fetchGameVersionListMock).toHaveBeenCalledTimes(1);

    let secondResult: unknown;
    await act(async () => {
      secondResult = await result.current.getGameVersionList();
    });
    expect(fetchGameVersionListMock).toHaveBeenCalledTimes(2);
    expect(secondResult).toEqual(versions);

    let thirdResult: unknown;
    await act(async () => {
      thirdResult = await result.current.getGameVersionList();
    });
    expect(fetchGameVersionListMock).toHaveBeenCalledTimes(2);
    expect(thirdResult).toEqual(versions);
  });
});
