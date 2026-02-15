import {
	type Accessor,
	createContext,
	createEffect,
	createSignal,
	type ParentProps,
	type Setter,
	useContext as solidUseContext,
} from "solid-js";

import type { FeatureRef } from "./api";
import { useMap } from "./map";

export type ContextStore = {
	activeFeature: Accessor<FeatureRef | null>;
	setActiveFeature: Setter<FeatureRef | null>;
};

const ContextContext = createContext<ContextStore>();

export const ContextProvider = (props: ParentProps) => {
	const [activeFeature, setActiveFeature] = createSignal<FeatureRef | null>(
		null,
	);

	const map = useMap();
	createEffect(() => {
		const selection = map.selectedFeature();
		setActiveFeature(selection && "type" in selection ? selection : null);

		// todo: handle point search
	});

	const store = {
		activeFeature,
		setActiveFeature,
	};

	return (
		<ContextContext.Provider value={store}>
			{props.children}
		</ContextContext.Provider>
	);
};

export const useContext = (): ContextStore => {
	const context = solidUseContext(ContextContext);
	if (!context) throw new Error("missing context context");

	return context;
};
