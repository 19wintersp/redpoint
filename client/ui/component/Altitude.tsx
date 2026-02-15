import type { Altitude } from "redpoint/db";
import { useTranslation } from "../../lang";

export default function(props: Altitude) {
	const { t } = useTranslation();

	const formatAltitude = (): string => {
		if (
			props.datum === "std" &&
			props.distance.unit === "ft" &&
			props.distance.value % 100 === 0
		) {
			const level = Math.round(props.distance.value / 100)
				.toString()
				.padStart(3, "0");
			return `FL${level}`;
		}

		return t("altitude", {
			datum: props.datum,
			...props.distance,
		});
	};

	return <span class="formatted-altitude">{formatAltitude()}</span>;
}
