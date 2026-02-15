import type { Point } from "redpoint/api";

import { useTranslation } from "../../lang";
import { useSettings } from "../../settings";

export const SETTINGS_KEY = "coord-format";
export const FORMAT_IDS = ["dms", "dms-short", "decimal"] as const;
export const DEFAULT_FORMAT = "dms";

export type PointFormat = typeof FORMAT_IDS[number];

export default function(props: Point) {
	const settings = useSettings();
	const { formatNumber } = useTranslation();

	const formatted = (value: number, lon: boolean): string => {
		const sign = value >= 0 ? (lon ? "E" : "N") : lon ? "W" : "S";
		const degDigits = lon ? 3 : 2;

		const deg = Math.abs(value);
		const min = (deg % 1) * 60;
		const sec = (min % 1) * 60;

		const degStr = Math.floor(deg).toString().padStart(degDigits, "0");
		const minStr = Math.floor(min).toString().padStart(2, "0");
		const secStr = Math.floor(sec).toString().padStart(2, "0");
		const subSec = sec % 1;

		switch (settings.get<PointFormat>(SETTINGS_KEY, DEFAULT_FORMAT)) {
			case "dms": {
				let subSecStr = formatNumber(subSec);
				if (subSecStr.startsWith("0")) subSecStr = subSecStr.replace("0", "");
				return `${degStr}° ${minStr}′ ${secStr}${subSecStr}″ ${sign}`;
			}

			case "dms-short": {
				const subSecStr = Math.floor(subSec * 1000)
					.toString()
					.padStart(3, "0");
				return `${degStr}${minStr}${secStr}.${subSecStr}${sign}`;
			}

			case "decimal":
				return `${formatNumber(deg)} ${sign}`;
		}
	};

	return (
		<span class="formatted-point">
			<span class="formatted-lat">{formatted(props.lat, false)}</span>{" "}
			<span class="formatted-lon">{formatted(props.lon, true)}</span>
		</span>
	);
}
