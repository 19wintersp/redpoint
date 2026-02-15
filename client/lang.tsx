import {
	FluentBundle,
	FluentResource,
	type FluentVariable,
} from "@fluent/bundle";
import { negotiateLanguages } from "@fluent/langneg";
import {
	type Accessor,
	createContext,
	createResource,
	type ParentProps,
	useContext,
} from "solid-js";

import _TRANSLATIONS from "../public/lang/index.json?inline";
import { useSettings } from "./settings";

export const TRANSLATIONS = _TRANSLATIONS as any as {
	available: string[];
	default: string;
};
const SETTINGS_KEY = "language";

const COMMON_RESOURCE = new FluentResource(`
number = { $value }
date-time = { $value }
`);

export type TranslationStore = {
	t: (key: string, args?: Record<string, FluentVariable>) => string;
	formatDateTime: (value: number | Date) => string;
	formatNumber: (value: number) => string;
	preferredLanguage: Accessor<string | null>;
	setLanguage: (language: string) => void;
};

export const TranslationContext = createContext<TranslationStore>();

export const TranslationProvider = (props: ParentProps) => {
	const resourceCache = new Map<string, FluentResource>();
	const getResource = async (locale: string): Promise<FluentResource> => {
		const cached = resourceCache.get(locale);
		if (cached) return cached;

		const response = await fetch(`/lang/${locale}.ftl`);
		const resource = new FluentResource(await response.text());
		resourceCache.set(locale, resource);
		return resource;
	};

	const settings = useSettings();
	const getLanguage = () => settings.get<string | null>(SETTINGS_KEY, null);
	const setLanguage = (language: string) =>
		settings.set(SETTINGS_KEY, language);

	const [bundleStore] = createResource(
		() => getLanguage() ?? "",
		async (language) => {
			const locales = negotiateLanguages(
				(language ? [language] : [])
					.concat(navigator.languages)
					.concat([TRANSLATIONS.default]),
				TRANSLATIONS.available,
				{ defaultLocale: TRANSLATIONS.default },
			);

			const bundle = new FluentBundle(locales);

			bundle.addResource(COMMON_RESOURCE);

			const resources = await Promise.all(locales.map(getResource));
			resources.forEach((resource) => {
				bundle.addResource(resource);
			});

			return bundle;
		},
	);

	const t = (key: string, args?: Record<string, FluentVariable>): string => {
		if (bundleStore.state !== "ready" && bundleStore.state !== "refreshing")
			return "";

		const bundle = bundleStore();
		const message = bundle.getMessage(key);
		return message?.value ? bundle.formatPattern(message.value, args) : key;
	};

	const store = {
		t,
		formatDateTime: (value: number | Date): string => t("date-time", { value }),
		formatNumber: (value: number): string => t("number", { value }),
		preferredLanguage: getLanguage,
		setLanguage,
	};

	return (
		<TranslationContext.Provider value={store}>
			{props.children}
		</TranslationContext.Provider>
	);
};

export const useTranslation = (): TranslationStore => {
	const translation = useContext(TranslationContext);
	if (!translation) throw new Error("missing translation context");

	return translation;
};
