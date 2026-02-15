import type { Procedure } from "redpoint/api";

import {
	bool,
	distance,
	enumerated,
	feature,
	Fields,
	plain,
	point,
	translated,
} from "../../component/feature";

export default function (props: Procedure) {
	return (
		<Fields
			type="procedure"
			data={props}
			fields={{
				designator: plain,
				type: enumerated(),
				instruction: plain,
				rnp: translated("distance", { unit: "nm" }),
				lighted: bool,
				multiple: bool,
				elevation: distance,
				location: point,
				aerodrome: feature,
			}}
		/>
	);
}
