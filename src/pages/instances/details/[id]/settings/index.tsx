import {
  Box,
  Button,
  Collapse,
  HStack,
  Image,
  Link,
  Switch,
  Text,
  VStack,
} from "@chakra-ui/react";
import { useRouter } from "next/router";
import { useCallback } from "react";
import { Trans, useTranslation } from "react-i18next";
import { ChakraColorSelectPopover } from "@/components/chakra-color-selector";
import Editable from "@/components/common/editable";
import {
  OptionItemGroup,
  OptionItemGroupProps,
} from "@/components/common/option-item";
import GameSettingsGroups from "@/components/game-settings-groups";
import { InstanceIconSelectorPopover } from "@/components/instance-icon-selector";
import { useLauncherConfig } from "@/contexts/config";
import { useInstanceSharedData } from "@/contexts/instance";
import { useSharedModals } from "@/contexts/shared-modal";
import { useToast } from "@/contexts/toast";
import { InstanceService } from "@/services/instance";
import {
  getInstanceIconSrc,
  getInstanceIconVersion,
  isInstanceNameInvalid,
} from "@/utils/instance";

const InstanceSettingsPage = () => {
  const router = useRouter();
  const toast = useToast();
  const { t } = useTranslation();
  const { config, update } = useLauncherConfig();
  const primaryColor = config.appearance.theme.primaryColor;
  const { openGenericConfirmDialog } = useSharedModals();

  const { id } = router.query;
  const instanceId = Array.isArray(id) ? id[0] : id;

  const {
    summary,
    updateSummaryInContext,
    gameConfig: instanceGameConfig,
    handleUpdateInstanceConfig,
    handleResetInstanceGameConfig,
  } = useInstanceSharedData();
  const useSpecGameConfig = summary?.useSpecGameConfig || false;

  const handleRenameInstance = useCallback(
    async (name: string) => {
      if (!instanceId) return;
      const response = await InstanceService.renameInstance(instanceId, name);
      if (response.status === "success") {
        const newInstanceId = instanceId.replace(/:[^:]*$/, `:${name}`);

        await router.replace(
          {
            pathname: router.pathname,
            query: { ...router.query, id: newInstanceId },
          },
          undefined,
          { shallow: true }
        );

        // Sync frontend state after both backend state and route id are updated.
        updateSummaryInContext("versionPath", response.data);
        updateSummaryInContext("name", name);
        updateSummaryInContext("id", newInstanceId);

        if (config.states.shared.selectedInstanceId === instanceId) {
          update("states.shared.selectedInstanceId", newInstanceId);
        } // update in frontend to prevent error toast
      } else
        toast({
          title: response.message,
          description: response.details,
          status: "error",
        });
    },
    [
      config.states.shared.selectedInstanceId,
      instanceId,
      router,
      toast,
      update,
      updateSummaryInContext,
    ]
  );

  const instanceSpecSettingsGroups: OptionItemGroupProps[] = [
    {
      items: [
        {
          title: t("InstanceSettingsPage.name"),
          children: (
            <Editable
              isTextArea={false}
              value={summary?.name || ""}
              onEditSubmit={handleRenameInstance}
              textProps={{ className: "secondary-text", fontSize: "xs-sm" }}
              inputProps={{ fontSize: "xs-sm" }}
              formErrMsgProps={{ fontSize: "xs-sm" }}
              checkError={isInstanceNameInvalid}
              localeKey="InstanceSettingsPage.errorMessage"
              flex={1}
            />
          ),
        },
        {
          title: t("InstanceSettingsPage.description"),
          children: (
            <Editable
              isTextArea={true}
              value={summary?.description || ""}
              onEditSubmit={(value) => {
                handleUpdateInstanceConfig("description", value);
              }}
              textProps={{ className: "secondary-text", fontSize: "xs-sm" }}
              inputProps={{ fontSize: "xs-sm" }}
              flex={1}
            />
          ),
        },
        {
          title: t("InstanceSettingsPage.icon"),
          children: (
            <HStack>
              <Image
                src={getInstanceIconSrc(
                  summary?.iconSrc,
                  summary?.versionPath,
                  getInstanceIconVersion(summary?.id)
                )}
                alt={summary?.iconSrc}
                boxSize="28px"
                fallbackSrc="/images/icons/JEIcon_Release.png"
              />
              <InstanceIconSelectorPopover
                value={summary?.iconSrc}
                onIconSelect={(value) => {
                  handleUpdateInstanceConfig("iconSrc", value);
                }}
                versionPath={summary?.versionPath}
                instanceId={summary?.id}
              />
            </HStack>
          ),
        },
        {
          title: t("InstanceSettingsPage.colorTag"),
          children: (
            <ChakraColorSelectPopover
              current={summary?.tag || ""}
              size="xs"
              withUnselectButton
              onColorSelect={(value) => {
                handleUpdateInstanceConfig("tag", value);
              }}
              onUnselect={() => {
                handleUpdateInstanceConfig("tag", null);
              }}
            />
          ),
        },
        {
          title: t("InstanceDetailsLayout.secMenu.star"),
          children: (
            <Switch
              colorScheme={primaryColor}
              isChecked={Boolean(summary?.starred)}
              onChange={(event) => {
                handleUpdateInstanceConfig("starred", event.target.checked);
              }}
            />
          ),
        },
      ],
    },
    {
      items: [
        {
          title: t("InstanceSettingsPage.applySettings"),
          children: (
            <Switch
              colorScheme={primaryColor}
              isChecked={useSpecGameConfig}
              onChange={(event) => {
                handleUpdateInstanceConfig(
                  "useSpecGameConfig",
                  event.target.checked
                );
              }}
            />
          ),
        },
        ...(useSpecGameConfig && instanceGameConfig
          ? [
              {
                title: t("InstanceSettingsPage.resetSettings"),
                description: t("InstanceSettingsPage.resetSettingsDesc"),
                children: (
                  <Button
                    colorScheme="red"
                    variant="subtle"
                    size="xs"
                    onClick={() => {
                      openGenericConfirmDialog({
                        title: t("ResetInstanceConfigConfirmDialog.title"),
                        body: t("ResetInstanceConfigConfirmDialog.body"),
                        isAlert: true,
                        onOKCallback: handleResetInstanceGameConfig,
                        showSuppressBtn: true,
                        suppressKey: "resetInstanceSpecConfig",
                      });
                    }}
                  >
                    {t("InstanceSettingsPage.reset")}
                  </Button>
                ),
              },
              {
                title: t(
                  "GlobalGameSettingsPage.versionIsolation.settings.title"
                ),
                children: (
                  <Switch
                    colorScheme={primaryColor}
                    isChecked={instanceGameConfig.versionIsolation}
                    onChange={(event) => {
                      handleUpdateInstanceConfig(
                        "specGameConfig.versionIsolation",
                        event.target.checked
                      );
                      // updateSummaryInContext("isVersionIsolated", event.target.checked)
                    }}
                  />
                ),
              },
            ]
          : []),
      ],
    },
  ];

  return (
    <Box height="100%" overflowY="auto">
      <VStack overflow="clip" align="stretch" spacing={4} flex="1">
        {instanceSpecSettingsGroups.map((group, index) => (
          <OptionItemGroup
            title={group.title}
            items={group.items}
            key={index}
          />
        ))}
        {!useSpecGameConfig && (
          <Text className="secondary-text" fontSize="xs-sm" textAlign="center">
            <Trans
              i18nKey="InstanceSettingsPage.tipsToGlobal.content"
              components={{
                toGlobal: (
                  <Link
                    color={`${primaryColor}.500`}
                    onClick={() => {
                      router.push("/settings/global-game");
                    }}
                  />
                ),
              }}
            />
          </Text>
        )}
      </VStack>
      <Box h={4} />
      <Collapse in={useSpecGameConfig} animateOpacity>
        {useSpecGameConfig && instanceGameConfig && (
          <GameSettingsGroups
            gameConfig={instanceGameConfig}
            updateGameConfig={(key: string, value: any) => {
              handleUpdateInstanceConfig(`specGameConfig.${key}`, value);
            }}
          />
        )}
      </Collapse>
    </Box>
  );
};

export default InstanceSettingsPage;
