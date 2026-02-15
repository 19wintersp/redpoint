import { For } from "solid-js";
import { useTranslation } from "../../lang";
import { LAYER_IDS, useMap } from "../../map";
import Icon from "../component/Icon";
import { default as Pane, type PaneProps } from "../component/Pane";

import "./Layers.css";

export default function (props: Omit<PaneProps, "title" | "children">) {
	const { t } = useTranslation();
	const map = useMap();

	return (
		<Pane title={t("pane-layers-title")} {...props}>
			<div class="pane-layers">
				<For each={LAYER_IDS}>
					{(layer) => (
						<div class="pane-layers-row">
							<label>
								<input
									type="checkbox"
									checked={map.activeLayers().has(layer)}
									onChange={(event) =>
										map.setLayerActive(layer, event.currentTarget.checked)
									}
								/>
								<span>{t(`pane-layers-layer-${layer}`)}</span>
							</label>

							<div
								classList={{
									"pane-layers-hidden": true,
									transparent:
										map.isLayerVisible(layer) || !map.activeLayers().has(layer),
								}}
							>
								<Icon icon="asterisk" noSuffix fill="fg2" />
							</div>
						</div>
					)}
				</For>

				<div class="pane-layers-hidden-legend">
					<Icon icon="asterisk" noSuffix fill="fg2" />
					<span>{t("pane-layers-hidden")}</span>
				</div>
			</div>
		</Pane>
	);
}
