import "remixicon/fonts/remixicon.css";

import type { ThemeKey } from "../../theme";
import type { JSX } from "solid-js/jsx-runtime";

export type IconProps = {
	icon: string;
	fill?: ThemeKey;
	noSuffix?: boolean;
	style?: JSX.CSSProperties,
};

export default function (props: IconProps) {
	return (
		<i
			class={`ri-${props.icon}${props.noSuffix ? "" : "-line"}`}
			style={{
				"font-size": "16px",
				color: props.fill ? `var(--${props.fill})` : undefined,
				...props.style,
			}}
		></i>
	);
}
