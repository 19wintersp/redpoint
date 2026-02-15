import type { Navaid } from "redpoint/api";

import {
	distance,
	Features,
	Fields,
	plain,
	point,
} from "../../component/feature";
import { For } from "solid-js";

export default function (props: Navaid) {
	return (
		<>
			<Fields
				type="navaid"
				data={props}
				fields={{
					designator: plain,
					name: plain,
					location: point,
				}}
			/>

			<For each={props.components}>
				{(component) => (
					<Fields
						type="navaid-component"
						title={`feature-navaid-component-${component.type}`}
						data={component}
						fields={{
							designator: plain,
							channel: plain,
							angle: plain,
							distance: distance,
							location: point,
						}}
					/>
				)}
			</For>

			<Features titleKey="feature-navaid-points" features={props.points} />
		</>
	);
}
