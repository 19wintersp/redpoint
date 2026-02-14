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

const TRANSLATIONS = _TRANSLATIONS as any as {
	available: string[];
	default: string;
};
const SETTINGS_KEY = "language";

export type TranslationStore = {
	t: (key: string, args?: Record<string, FluentVariable>) => string;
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
			console.log(`getting languages for ${language}`);

			const locales = negotiateLanguages(
				(language ? [language] : []).concat(navigator.languages),
				TRANSLATIONS.available,
				{ defaultLocale: TRANSLATIONS.default },
			);

			const bundle = new FluentBundle(locales);

			const resources = await Promise.all(locales.map(getResource));
			resources.forEach((resource) => {
				bundle.addResource(resource);
			});

			return bundle;
		},
	);

	const store = {
		t: (key: string, args?: Record<string, FluentVariable>): string => {
			if (bundleStore.state !== "ready" && bundleStore.state !== "refreshing")
				return "";

			const bundle = bundleStore();
			const message = bundle.getMessage(key);
			return message?.value ? bundle.formatPattern(message.value, args) : key;
		},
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
