import type { Route, RoutePoint, RouteSegment } from "redpoint/api";
import { For, Show } from "solid-js";

import { useTranslation } from "../../../lang";
import Icon from "../../component/Icon";
import { altitude, enumerated, Fields, feature, plain } from "../../component/feature";

export default function (props: Route) {
	const { t } = useTranslation();

	return (
		<>
			<Fields
				type="route"
				data={props}
				fields={{
					designator: plain,
					military: enumerated("feature-military-"),
				}}
			/>

			<For each={props.sections}>
				{(section) => (
					<div
						class="feature-data feature-table feature-routes-table"
						style={{
							"--n": 2,
						}}
					>
						<For
							each={
								section.points.map((point, i) => [
									point,
									section.segments[i],
								]) as [RoutePoint, RouteSegment | undefined][]
							}
						>
							{([point, segment]) => (
								<>
									<span>
										{feature({
											type: "route-point",
											field: "point",
											value: point.point,
										})}
									</span>
									<span>{point.report && t("feature-route-report")}</span>

									<Show when={segment}>
										<span>
											<Icon
												icon="arrow-up"
												style={{
													visibility: segment?.reverse ? "visible" : "hidden",
												}}
												fill="fg2"
											/>
											<Icon
												icon="arrow-down"
												style={{
													visibility: segment?.forward ? "visible" : "hidden",
												}}
												fill="fg2"
											/>
										</span>
										<span>
											{altitude({
												type: "route-segment",
												field: "lower_limit",
												value: segment?.lower_limit,
											})}
											-
											{altitude({
												type: "route-segment",
												field: "upper_limit",
												value: segment?.upper_limit,
											})}
										</span>
									</Show>
								</>
							)}
						</For>
					</div>
				)}
			</For>
		</>
	);
}
