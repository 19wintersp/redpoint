import { type Accessor, For, type JSX } from "solid-js";

import Icon from "./component/Icon";

import "./Toolbar.css";
import { useTranslation } from "../lang";
import { useMap } from "../map";

export type Tab = {
	id: string;
	icon: string;
};

export type ToolbarProps = {
	tabs: Tab[];
	activeTabs: Accessor<Set<string>>;
	toggleTab: (tab: string) => void;
};

const TabButton = (
	props: { tab: Tab } & JSX.ButtonHTMLAttributes<HTMLButtonElement>,
) => {
	const { t } = useTranslation();
	return (
		<button
			class="toolbar-tab"
			style={{
				"--tooltip": t(`toolbar-tab-${props.tab.id}`),
			}}
			type="button"
			{...props}
		>
			<Icon icon={props.tab.icon} />
		</button>
	);
};

export default function (props: ToolbarProps) {
	const map = useMap();

	const zoom = (delta: number) => () => map.zoom(delta);

	return (
		<div id="toolbar">
			<For each={props.tabs}>
				{(tab) => (
					<TabButton
						tab={tab}
						classList={{
							active: props.activeTabs().has(tab.id),
						}}
						onClick={() => props.toggleTab(tab.id)}
						{...props}
					/>
				)}
			</For>

			<div class="toolbar-spacer"></div>

			<TabButton
				tab={{ id: "zoom-in", icon: "add" }}
				classList={{ zoom: true }}
				onClick={zoom(1)}
			/>
			<TabButton
				tab={{ id: "zoom-out", icon: "subtract" }}
				classList={{ zoom: true }}
				onClick={zoom(-1)}
			/>
		</div>
	);
}
