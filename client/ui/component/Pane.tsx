import type { ParentProps } from "solid-js";

import "./Pane.css";
import Icon from "./Icon";

export type PaneProps = {
	title: string;
	onClose?: () => void;
	show?: boolean;
} & ParentProps;

export default function (props: PaneProps) {
	return (
		<div class="pane" classList={{ "pane-show": props.show ?? true }}>
			<div class="pane-header">
				<h1>{props.title}</h1>

				<button type="button" onClick={props.onClose ?? (() => {})}>
					<Icon icon="close" fill="fg1" />
				</button>
			</div>

			{props.children}
		</div>
	);
}
