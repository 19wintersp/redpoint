import { render } from "solid-js/web";

import { TranslationProvider } from "./lang.tsx";
import { SettingsProvider } from "./settings.tsx";
import { App } from "./ui";

const root = document.getElementById("root");

if (root)
	render(
		() => (
			<SettingsProvider>
				<TranslationProvider>
					<App />
				</TranslationProvider>
			</SettingsProvider>
		),
		root,
	);
