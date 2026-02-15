import { useTranslation } from "../lang";
import Icon from "./component/Icon";

import "./Search.css";

export type SearchProps = {
	search: (search: string | null) => void;
};

export default function (props: SearchProps) {
	const { t } = useTranslation();

	let input!: HTMLInputElement;

	return (
		<div class="search-container">
			<div class="search-icon">
				<Icon icon="search" fill="fg2" />
			</div>

			<input
				class="search-input"
				type="search"
				ref={input}
				placeholder={t("search-placeholder")}
				onKeyUp={(event) => {
					if (event.key === "Enter") {
						props.search(input.value || null);
						input.blur();
					}
				}}
			/>
		</div>
	);
}
