import type { Obstacle } from "redpoint/api";

import {
	bool,
	distance,
	Fields,
	plain,
	point,
} from "../../component/feature";

export default function (props: Obstacle) {
	return (
		<Fields
			type="obstacle"
			data={props}
			fields={{
				designator: plain,
				type: plain,
				lighted: bool,
				multiple: bool,
				elevation: distance,
				location: point,
			}}
		/>
	);
}
