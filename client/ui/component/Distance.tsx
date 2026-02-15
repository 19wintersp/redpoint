import type { Distance } from "redpoint/db";
import { useTranslation } from "../../lang";

export default function(props: Distance) {
	const { t } = useTranslation();
	return <span class="formatted-distance">{t("distance", props)}</span>;
}
