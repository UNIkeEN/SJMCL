import { convertFileSrc } from "@tauri-apps/api/core";
import { t } from "i18next";
import { ModLoaderType } from "@/enums/instance";
import { GameDirectory } from "@/models/config";
import { InstanceSummary } from "@/models/instance/misc";
import { isDirNameInvalid } from "@/utils/string";

export const generateInstanceDesc = (instance: InstanceSummary) => {
  if (instance.modLoader.loaderType === ModLoaderType.Unknown) {
    return instance.version || "";
  }
  return [
    instance.version,
    `${instance.modLoader.loaderType} ${parseModLoaderVersion(instance.modLoader.version || "")}`,
  ]
    .filter(Boolean)
    .join(", ");
};

const SPECIAL_GAME_DIR_NAMES = [
  "CURRENT_DIR",
  "APP_DATA_SUBDIR",
  "OFFICIAL_DIR",
];

export const isSpecialGameDir = (dir: string | GameDirectory): boolean => {
  const name = typeof dir === "string" ? dir : dir.name;
  return SPECIAL_GAME_DIR_NAMES.includes(name);
};

export const getGameDirName = (dir: string | GameDirectory) => {
  const name = typeof dir === "string" ? dir : dir.name;

  return isSpecialGameDir(name)
    ? t(
        `GlobalGameSettingsPage.directories.settings.directories.special.${name}`
      )
    : name;
};

// Bumped after uploading a custom instance icon so only the affected image URL
// changes instead of adding a fresh cache-busting query on every render.
const instanceIconVersions = new Map<string, number>();

export const bumpInstanceIconVersion = (instanceId?: string) => {
  if (!instanceId) return;
  instanceIconVersions.set(instanceId, Date.now());
};

export const getInstanceIconVersion = (instanceId?: string): number =>
  instanceId ? (instanceIconVersions.get(instanceId) ?? 0) : 0;

export const getInstanceIconSrc = (
  src?: string,
  versionPath?: string,
  cacheKey?: string | number
): string => {
  if (!src) return "";
  if (!versionPath) return src;
  if (src !== "custom") return src;

  const iconSrc = convertFileSrc(`${versionPath}/icon`);
  return cacheKey ? `${iconSrc}?v=${cacheKey}` : iconSrc;
};

export const parseModLoaderVersion = (version: string): string => {
  const patterns = [
    {
      // Forge: "1.16.5-forge-36.2.39" (Including NeoForge 1.20.1)
      regex: /([\d.]+)-forge-([\d.]+)/,
      getVersion: (match: RegExpMatchArray) => match[2],
    },
    {
      // NeoForge: "neoforge-21.4.121" (Not processed for "21.10.0-beta" or "0.25w14craftmine.3-beta")
      regex: /(neoforge-)?([a-zA-Z0-9.-]+)(-beta)?/,
      getVersion: (match: RegExpMatchArray) => match[2],
    },
  ];

  for (const { regex, getVersion } of patterns) {
    const match = version.match(regex);
    if (match) {
      return getVersion(match);
    }
  }

  return version;
};

export const isInstanceNameInvalid = (value: string): number => {
  // return number as specific error index (e.g. for displaying error message in Editable)
  if (value.toLowerCase() === "sjmclcfg") return 2;
  return isDirNameInvalid(value);
};
