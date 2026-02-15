import type { Fir } from "redpoint/api";

import {
	Fields,
	plain,
} from "../../component/feature";

export default function (props: Fir) {
	return (
		<Fields
			type="fir"
			data={props}
			fields={{
				designator: plain,
				name: plain,
			}}
		/>
	);
}
