import { type Accessor, createEffect } from "solid-js";

import { useSettings } from "./settings";

export const SETTINGS_KEY = "theme";

const THEMES: Record<ThemeId, Theme> = {
	light: {
		backdrop: "#fff",
		bg0: "#e4e4e7",
		bg1: "#fafafa",
		bg2: "#fafafa",
		fg0: "#000",
		fg1: "#111",
		fg2: "#222",
		border: "#0002",
	},
	dark: {
		backdrop: "#000",
		bg0: "#09090b",
		bg1: "#18181b",
		bg2: "#27272a",
		fg0: "#fafafa",
		fg1: "#e4e4e7",
		fg2: "#a1a1aa",
		border: "#fff2",
	},
};
export const THEME_IDS = ["light", "dark"] as const;
export const DEFAULT_THEME = "dark";

export type ThemeId = typeof THEME_IDS[number];
export type ThemeKey =
	| "backdrop"
	| "bg0"
	| "bg1"
	| "bg2"
	| "fg0"
	| "fg1"
	| "fg2"
	| "border";
export type Theme = Record<ThemeKey, string>;

export const useTheme = (): Accessor<Theme> => {
	const settings = useSettings();
	return () => THEMES[settings.get<ThemeId>(SETTINGS_KEY, DEFAULT_THEME)];
};

export const ThemeManager = () => {
	const getTheme = useTheme();

	createEffect(() => {
		const theme = getTheme();

		for (const [key, value] of Object.entries(theme)) {
			document.body.style.setProperty(`--${key}`, value);
		}
	});

	return "";
};
