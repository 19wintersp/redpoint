import { createContext, type ParentProps, useContext } from "solid-js";
import { createStore } from "solid-js/store";

type SettingsCache = Record<string, string>;

export type SettingsStore = {
	get: <T>(key: string, fallback: T) => T;
	set: <T>(key: string, value: T) => void;
};

const SettingsContext = createContext<SettingsStore>();

export const SettingsProvider = (props: ParentProps) => {
	const [cache, setCache] = createStore<SettingsCache>({});

	const store = {
		get<T>(key: string, fallback: T): T {
			const cached = cache[key];
			if (cached) return JSON.parse(cached);

			const stored = localStorage.getItem(key);
			if (stored) {
				setCache(key, () => stored);
				return JSON.parse(stored);
			}

			return fallback;
		},
		set<T>(key: string, value: T) {
			const serialised = JSON.stringify(value);

			localStorage.setItem(key, serialised);
			setCache(key, () => serialised);
		},
	};

	return (
		<SettingsContext.Provider value={store}>
			{props.children}
		</SettingsContext.Provider>
	);
};

export const useSettings = (): SettingsStore => {
	const settings = useContext(SettingsContext);
	if (!settings) throw new Error("missing settings context");

	return settings;
};
