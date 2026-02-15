import type { Hold } from "redpoint/api";

import {
	altitude,
	distance,
	enumerated,
	feature,
	Fields,
	plain,
	speed,
	translated,
} from "../../component/feature";

export default function (props: Hold) {
	return (
		<Fields
			type="hold"
			data={props}
			fields={{
				point: feature,
				inbound_course: translated("feature-bearing"),
				turn_direction: enumerated(),
				length_distance: distance,
				length_time: translated(),
				upper_limit: altitude,
				lower_limit: altitude,
				speed_limit: speed,
				instruction: plain,
			}}
		/>
	);
}
