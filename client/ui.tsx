import { useTranslation } from "./lang";

export const App = () => {
	const { t } = useTranslation();

	return <p>{t("hello", { name: "Redpoint" })}</p>;
};
