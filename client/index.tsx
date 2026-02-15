import { render } from "solid-js/web";

import { TranslationProvider } from "./lang";
import { MapProvider } from "./map";
import { SettingsProvider } from "./settings";
import { ThemeManager } from "./theme";
import App from "./ui/App";

import "./index.css";
import { ContextProvider } from "./context";

const root = document.getElementById("root");
const map = document.getElementById("map");

if (root && map)
	render(
		() => (
			<SettingsProvider>
				<TranslationProvider>
					<MapProvider container={map}>
						<ContextProvider>
							<ThemeManager />

							<App />
						</ContextProvider>
					</MapProvider>
				</TranslationProvider>
			</SettingsProvider>
		),
		root,
	);
