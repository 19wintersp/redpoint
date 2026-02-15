import type { Speed } from "redpoint/db";
import { useTranslation } from "../../lang";

export default function(props: Speed) {
	const { t } = useTranslation();
	return <span class="formatted-speed">{t("speed", props)}</span>;
}
