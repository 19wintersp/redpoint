import type { Aerodrome } from "redpoint/api";

import {
	bool,
	distance,
	enumerated,
	Features,
	Fields,
	plain,
	point,
	Table,
	translated,
} from "../../component/feature";
import { createResource, Show, Suspense } from "solid-js";
import Throbber from "../../component/Throbber";
import { getMetar, getTaf } from "../../../api";

export default function (props: Aerodrome) {
	const [metar] = createResource(
		() => props.icao,
		(icao) => getMetar(icao),
	);
	const [taf] = createResource(
		() => props.icao,
		(icao) => getTaf(icao),
	);

	return (
		<>
			<Fields
				type="aerodrome"
				data={props}
				fields={{
					icao: plain,
					iata: plain,
					name: plain,
					kind: enumerated(),
					private: bool,
					military: enumerated("feature-military-"),
					elevation: distance,
					abandoned: bool,
					arp: point,
				}}
			/>

			<Suspense
				fallback={
					<div class="feature-fallback">
						<Throbber />
					</div>
				}
			>
				<Show when={metar() && taf()}>
					<Fields
						type="aerodrome-meteo"
						title
						data={{
							metar: metar(),
							taf: taf(),
						}}
						fields={{ metar: plain, taf: plain }}
					/>
				</Show>
			</Suspense>

			<Table
				type="runways"
				rows={props.runways}
				fields={{
					designator: plain,
					bearing: translated("feature-bearing"),
					length: distance,
					width: distance,
				}}
			/>

			<Features titleKey="feature-procedures" features={props.procedures} />
		</>
	);
}
