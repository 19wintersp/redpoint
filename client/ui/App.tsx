import { createEffect, createSignal, For, Match, Switch } from "solid-js";
import { Dynamic } from "solid-js/web";

import { useContext } from "../context";
import FeaturePane from "./pane/Feature";
import Layers from "./pane/Layers";
import Settings from "./pane/Settings";
import Sources from "./pane/Sources";
import Search from "./Search";
import { type Tab, default as Toolbar } from "./Toolbar";

import "./App.css";
import SearchResults from "./pane/SearchResults";

const TABS: Tab[] = [
	{
		id: "layers",
		icon: "stack",
	},
	{
		id: "sources",
		icon: "database-2",
	},
	{
		id: "settings",
		icon: "settings-3",
	},
];

export default function App() {
	const { activeFeature, setActiveFeature } = useContext();

	const [activeTabs, setActiveTabs] = createSignal<Set<string>>(new Set());
	const [search, setSearch] = createSignal<string | null>(null);

	createEffect(() => {
		if (activeFeature()) setSearch(null);
	});

	return (
		<>
			<div class="app-column-container" id="app-left">
				<div class="app-column">
					<Search search={(search) => setSearch(search)} />

					<Switch>
						<Match when={search() !== null}>
							<SearchResults
								search={() => search()!}
								onClose={() => setSearch(null)}
							/>
						</Match>

						<Match when={activeFeature() !== null}>
							<FeaturePane
								feature={activeFeature()!}
								onClose={() => setActiveFeature(null)}
							/>
						</Match>
					</Switch>
				</div>
			</div>

			<div class="app-column-container" id="app-right">
				<div class="app-column">
					<For
						each={Object.entries({
							layers: Layers,
							sources: Sources,
							settings: Settings,
						})}
					>
						{([tab, component]) => (
							<Dynamic
								component={component}
								show={activeTabs().has(tab)}
								onClose={() => {
									setActiveTabs((tabs) => {
										tabs = new Set(tabs);
										tabs.delete(tab);
										return tabs;
									});
								}}
							/>
						)}
					</For>
				</div>
			</div>

			<div id="app-toolbar">
				<Toolbar
					tabs={TABS}
					activeTabs={activeTabs}
					toggleTab={(tab: string) =>
						setActiveTabs((tabs) => {
							tabs = new Set(tabs);
							if (tabs.has(tab)) {
								tabs.delete(tab);
							} else {
								tabs.add(tab);
							}

							return tabs;
						})
					}
				/>
			</div>
		</>
	);
}
