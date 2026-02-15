import type { Airspace } from "redpoint/api";

import {
	bool,
	enumerated,
	Fields,
	limit,
	plain,
} from "../../component/feature";

export default function (props: Airspace) {
	return (
		<Fields
			type="airspace"
			data={props}
			fields={{
				designator: plain,
				name: plain,
				kind: enumerated(),
				military: enumerated("feature-military-"),
				upper_limit: limit,
				lower_limit: limit,
				conditional: bool,
				class: enumerated(),
			}}
		/>
	);
}
