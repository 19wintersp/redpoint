import { createResource, Show, Suspense } from "solid-js";

import { type FeatureRef, type FeatureType, getFeature } from "../../api";
import { useTranslation } from "../../lang";
import { default as Pane, type PaneProps } from "../component/Pane";
import Throbber from "../component/Throbber";
import Aerodrome from "./feature/Aerodrome";
import Airspace from "./feature/Airspace";

import "./Feature.css";
import Fir from "./feature/Fir";
import Hold from "./feature/Hold";
import InstrumentPoint from "./feature/InstrumentPoint";
import Navaid from "./feature/Navaid";
import Obstacle from "./feature/Obstacle";
import Procedure from "./feature/Procedure";
import Route from "./feature/Route";
import Sigmet from "./feature/Sigmet";
import VisualPoint from "./feature/VisualPoint";

export type FeatureProps = {
	feature: FeatureRef;
} & Omit<PaneProps, "title" | "children">;

const FEATURES: Record<FeatureType, (feature: any) => any> = {
	aerodrome: Aerodrome,
	airspace: Airspace,
	fir: Fir,
	hold: Hold,
	"instrument-point": InstrumentPoint,
	navaid: Navaid,
	obstacle: Obstacle,
	procedure: Procedure,
	route: Route,
	sigmet: Sigmet,
	"visual-point": VisualPoint,
};

export default function (props: FeatureProps) {
	const { t } = useTranslation();
	const [feature] = createResource(
		() => props.feature,
		async (feature) => {
			return (
				await Promise.all([
					getFeature(feature),
					new Promise((resolve) => setTimeout(() => resolve(null), 500)),
				])
			)[0];
		},
	);

	const type = () => feature()?.feature.type;

	return (
		<Pane title={t(`feature-${props.feature.type}`)} {...props}>
			<Suspense
				fallback={
					<div class="feature-fallback">
						<Throbber />
					</div>
				}
			>
				<Show when={feature()}>
					{FEATURES[type()!]?.(feature())}
				</Show>
			</Suspense>
		</Pane>
	);
}
