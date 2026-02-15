import { type Accessor, createUniqueId, For } from "solid-js";

import { TRANSLATIONS, useTranslation } from "../../lang";
import { useSettings } from "../../settings";
import * as theme from "../../theme";
import { default as Pane, type PaneProps } from "../component/Pane";
import * as point from "../component/Point";

import "./Settings.css";

const Setting = (props: {
	value: Accessor<string | null>;
	setValue: (value: string) => void;
	values: string[];
	translationKey: string;
}) => {
	const { t } = useTranslation();
	const id = createUniqueId();

	return (
		<>
			<label for={id}>{t(props.translationKey)}</label>
			<select
				id={id}
				onChange={(event) => props.setValue(event.currentTarget.value)}
			>
				<For each={props.values}>
					{(value) => (
						<option value={value} selected={value === props.value()}>
							{t(`${props.translationKey}-${value}`)}
						</option>
					)}
				</For>
			</select>
		</>
	);
};

export default function (props: Omit<PaneProps, "title" | "children">) {
	const { t } = useTranslation();
	const settings = useSettings();
	const translation = useTranslation();

	return (
		<Pane title={t("pane-settings-title")} {...props}>
			<div class="pane-settings">
				<Setting
					value={() => translation.preferredLanguage() ?? TRANSLATIONS.default}
					setValue={(value) => translation.setLanguage(value)}
					values={TRANSLATIONS.available}
					translationKey="pane-settings-language"
				/>
				<Setting
					value={() => settings.get(theme.SETTINGS_KEY, theme.DEFAULT_THEME)}
					setValue={(value) => settings.set(theme.SETTINGS_KEY, value)}
					values={theme.THEME_IDS.concat([])}
					translationKey="pane-settings-theme"
				/>
				<Setting
					value={() => settings.get(point.SETTINGS_KEY, point.DEFAULT_FORMAT)}
					setValue={(value) => settings.set(point.SETTINGS_KEY, value)}
					values={point.FORMAT_IDS.concat([])}
					translationKey="pane-settings-point-format"
				/>
			</div>
		</Pane>
	);
}
