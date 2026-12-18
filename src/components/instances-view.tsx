import {
  Box,
  BoxProps,
  HStack,
  Highlight,
  Icon,
  Image,
  Input,
  Radio,
  RadioGroup,
  Text,
} from "@chakra-ui/react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { FaStar } from "react-icons/fa6";
import { GoDotFill } from "react-icons/go";
import { LuX } from "react-icons/lu";
import { CommonIconButton } from "@/components/common/common-icon-button";
import Empty from "@/components/common/empty";
import {
  OptionItemGroup,
  OptionItemProps,
} from "@/components/common/option-item";
import { WrapCardGroup } from "@/components/common/wrap-card";
import InstanceMenu from "@/components/instance-menu";
import { useLauncherConfig } from "@/contexts/config";
import { isChakraColor } from "@/enums/misc";
import { InstanceSummary } from "@/models/instance/misc";
import {
  generateInstanceDesc,
  getInstanceIconSrc,
  getInstanceIconVersion,
} from "@/utils/instance";

interface InstancesViewProps extends Omit<BoxProps, "onDoubleClick"> {
  instances: InstanceSummary[];
  selectedInstance: InstanceSummary | undefined;
  viewType: string;
  onSelectInstance?: (instance: InstanceSummary) => void;
  onSelectCallback?: () => void;
  onDoubleClick?: (instance: InstanceSummary) => void;
  withMenu?: boolean;
  withSearch?: boolean;
}

const InstancesView: React.FC<InstancesViewProps> = ({
  instances,
  selectedInstance,
  viewType,
  onSelectInstance,
  onSelectCallback = () => {},
  onDoubleClick,
  withMenu = true,
  withSearch = false,
  ...boxProps
}) => {
  const { t } = useTranslation();
  const { config, update } = useLauncherConfig();
  const primaryColor = config.appearance.theme.primaryColor;

  const [query, setQuery] = useState("");
  const showSearch = withSearch && viewType === "list";
  const searchQuery = showSearch ? query.trim().toLowerCase() : "";

  const handleSelectInstance = (instance: InstanceSummary) => {
    if (onSelectInstance) {
      onSelectInstance(instance);
    } else {
      update("states.shared.selectedInstanceId", instance.id);
    }
    onSelectCallback();
  };

  const filteredInstances = instances
    .map((instance) => ({
      instance,
      description: [generateInstanceDesc(instance), instance.description]
        .filter(Boolean)
        .join(", "),
    }))
    .filter(({ instance, description }) =>
      [instance.name, description].some((text) =>
        text.toLowerCase().includes(searchQuery)
      )
    );

  const listItems: OptionItemProps[] = filteredInstances.map(
    ({ instance, description }) => ({
      title: (
        <Text fontSize="xs-sm" noOfLines={1} wordBreak="break-all">
          <Highlight query={searchQuery} styles={{ bg: "yellow.200" }}>
            {instance.name}
          </Highlight>
        </Text>
      ),
      description: (
        <Text
          fontSize="xs"
          className="secondary-text"
          noOfLines={2}
          wordBreak="break-all"
        >
          <Highlight query={searchQuery} styles={{ bg: "yellow.200" }}>
            {description}
          </Highlight>
        </Text>
      ),
      titleExtra: (instance.modpackVersion != null ||
        instance.starred ||
        isChakraColor(instance.tag)) && (
        <HStack spacing={1}>
          {instance.modpackVersion != null && (
            <Text fontSize="xs-sm" color="gray.500">
              {instance.modpackVersion.startsWith("v")
                ? instance.modpackVersion
                : `v${instance.modpackVersion}`}
            </Text>
          )}
          {instance.starred && <Icon as={FaStar} color="yellow.500" />}
          {isChakraColor(instance.tag) && (
            <Icon as={GoDotFill} color={`${instance.tag}.500`} />
          )}
        </HStack>
      ),
      titleLineWrap: false,
      prefixElement: (
        <HStack spacing={2.5} pointerEvents="none">
          <Radio value={instance.id} colorScheme={primaryColor} />
          <Image
            boxSize="32px"
            src={getInstanceIconSrc(
              instance.iconSrc,
              instance.versionPath,
              getInstanceIconVersion(instance.id)
            )}
            alt={instance.name}
            fallbackSrc="/images/icons/JEIcon_Release.png"
          />
        </HStack>
      ),
      isFullClickZone: true,
      onClick: () => handleSelectInstance(instance),
      onDoubleClick: () => onDoubleClick?.(instance),
      children: withMenu ? (
        <InstanceMenu instance={instance} variant="buttonGroup" />
      ) : (
        <></>
      ),
      isChildrenIndependent: true,
    })
  );

  const gridItems = instances.map((instance) => ({
    cardContent: {
      title: (
        <HStack spacing={1} justify="center">
          {isChakraColor(instance.tag) && (
            <Icon as={GoDotFill} color={`${instance.tag}.500`} />
          )}
          <Text
            fontSize="xs-sm"
            className="ellipsis-text"
            fontWeight={
              selectedInstance?.id === instance.id ? "bold" : "normal"
            }
          >
            {instance.name}
          </Text>
        </HStack>
      ),
      description: generateInstanceDesc(instance) || String.fromCharCode(160),
      image: (
        <Image
          boxSize="36px"
          src={getInstanceIconSrc(
            instance.iconSrc,
            instance.versionPath,
            getInstanceIconVersion(instance.id)
          )}
          alt={instance.name}
          fallbackSrc="/images/icons/JEIcon_Release.png"
        />
      ),
      extraContent: (
        <HStack
          spacing={0.5}
          position="absolute"
          top={0.5}
          right={1}
          onClick={(e) => e.stopPropagation()}
          onDoubleClick={(e) => e.stopPropagation()}
        >
          {instance.starred && <Icon as={FaStar} color="yellow.500" />}
          {withMenu && <InstanceMenu instance={instance} />}
        </HStack>
      ),
    },
    isSelected: selectedInstance?.id === instance.id,
    isFullClickZone: true,
    radioValue: instance.id,
    onSelect: () => handleSelectInstance(instance),
    onDoubleClick: () => onDoubleClick?.(instance),
  }));

  return (
    <Box
      {...(showSearch && {
        display: "flex",
        flexDirection: "column",
        minH: 0,
      })}
      {...boxProps}
    >
      {showSearch && (
        <HStack p={2.5} flexShrink={0}>
          <Input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            size="xs"
            fontSize="sm"
            placeholder={t("InstancesView.searchPlaceholder")}
            aria-label="search"
            focusBorderColor={`${primaryColor}.500`}
          />
          {query && (
            <CommonIconButton
              icon={LuX}
              onClick={() => setQuery("")}
              size="xs"
              fontSize="sm"
              label={t("InstancesView.clearSearch")}
            />
          )}
        </HStack>
      )}
      <Box overflowY={showSearch ? "auto" : undefined}>
        {filteredInstances.length > 0 ? (
          <RadioGroup value={selectedInstance?.id}>
            {viewType === "list" ? (
              <OptionItemGroup items={listItems} />
            ) : (
              <WrapCardGroup items={gridItems} variant="radio" />
            )}
          </RadioGroup>
        ) : (
          <Empty withIcon={false} size="sm" />
        )}
      </Box>
    </Box>
  );
};

export default InstancesView;
