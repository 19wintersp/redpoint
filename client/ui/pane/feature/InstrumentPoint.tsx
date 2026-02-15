import type { InstrumentPoint } from "redpoint/api";

import {
	bool,
	feature,
	Features,
	Fields,
	plain,
	point,
} from "../../component/feature";

export default function (props: InstrumentPoint) {
	return (
		<>
			<Fields
				type="instrument-point"
				data={props}
				fields={{
					designator: plain,
					designated: bool,
					location: point,
					definition: feature,
				}}
			/>

			<Features titleKey="feature-holds" features={props.holds} />
			<Features titleKey="feature-routes" features={props.routes} />
		</>
	);
}
