import { type Accessor, createResource, Show, Suspense } from "solid-js";

import { search } from "../../api";
import { useTranslation } from "../../lang";
import { Features } from "../component/feature";
import { default as Pane, type PaneProps } from "../component/Pane";
import Throbber from "../component/Throbber";

export type SearchResultsProps = {
	search: Accessor<string>;
} & Omit<PaneProps, "title" | "children">;

export default function (props: SearchResultsProps) {
	const { t } = useTranslation();

	const [results] = createResource(props.search, (query) => search({ query }));

	return (
		<Pane title={t("pane-results-title")} {...props}>
			<div class="pane-results">
				<Suspense
					fallback={
						<div class="feature-fallback">
							<Throbber />
						</div>
					}
				>
					<Show when={results()}>
						<Features features={results()!} />
					</Show>

					<Show when={results()?.length === 0}>
						<span>{t("pane-results-none")}</span>
					</Show>
				</Suspense>
			</div>
		</Pane>
	);
}
