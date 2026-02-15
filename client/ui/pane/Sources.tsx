import type { Importer } from "redpoint/api";
import { createResource, For, Match, Switch } from "solid-js";

import {
	createSource,
	deleteSource,
	getSources,
	removeCachedSource,
} from "../../api";
import { useTranslation } from "../../lang";
import Icon from "../component/Icon";
import { default as Pane, type PaneProps } from "../component/Pane";
import Throbber from "../component/Throbber";

import "./Sources.css";

export default function (props: Omit<PaneProps, "title" | "children">) {
	const { t, formatDateTime } = useTranslation();

	const [sources, { mutate, refetch }] = createResource(getSources, {});

	setInterval(() => refetch(), 5000);

	const mutateRemove = (id: string) =>
		mutate((sources) => {
			if (!sources) return;

			sources = sources.concat([]);
			sources.splice(
				sources.findIndex((source) => id === source.id),
				1,
			);

			return sources;
		});

	let inputImporter!: HTMLSelectElement;
	let inputFile!: HTMLInputElement;

	return (
		<Pane title={t("pane-sources-title")} {...props}>
			<div class="pane-sources">
				<For each={sources()}>
					{(source) => (
						<>
							<span class="pane-sources-name">{source.name}</span>
							<span>
								<Switch>
									<Match when={source.state !== null}>
										{t(`pane-sources-state-${source.state}`)}
									</Match>
									<Match when={source.imported !== null}>
										{source.imported && formatDateTime(source.imported)}
									</Match>
								</Switch>
							</span>
							<Switch fallback={<Throbber />}>
								<Match when={source.state === null}>
									<button
										type="button"
										onClick={() => {
											mutateRemove(source.id);
											deleteSource(source.id).finally(() => refetch());
										}}
									>
										<Icon icon="delete-bin-2" fill="fg1" />
									</button>
								</Match>
								<Match when={source.state === "failure"}>
									<button
										type="button"
										onClick={() => {
											removeCachedSource(source.id);
											mutateRemove(source.id);
											refetch();
										}}
									>
										<Icon icon="close" fill="fg1" />
									</button>
								</Match>
							</Switch>
						</>
					)}
				</For>
			</div>

			<div class="pane-sources-new">
				<div class="pane-sources-new-header">
					<h2>{t("pane-sources-upload")}</h2>

					<button
						type="button"
						onClick={() => {
							const importer = inputImporter.value;
							const file = inputFile.files?.[0];

							if (importer && file) {
								mutate((sources) =>
									(sources ?? []).concat([
										{
											id: "",
											name: file.name,
											imported: null,
											state: "pending",
										},
									]),
								);

								createSource(importer as Importer, file)
									.then(() => {
										inputFile.value = "";
									})
									.finally(() => refetch());
							}
						}}
					>
						<Icon icon="upload" fill="fg1" />
					</button>
				</div>

				<label>
					<span>{t("pane-sources-upload-importer")}</span>
					<select ref={inputImporter}>
						<For each={["aixm", "nats-srd", "nats-vfr-db"]}>
							{(importer) => (
								<option value={importer}>
									{t(`pane-sources-upload-importer-${importer}`)}
								</option>
							)}
						</For>
					</select>
				</label>
				<label>
					<span>{t("pane-sources-upload-file")}</span>
					<input ref={inputFile} type="file" />
				</label>
			</div>
		</Pane>
	);
}
