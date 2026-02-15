import type { VisualPoint } from "redpoint/api";

import {
	enumerated,
	Fields,
	plain,
	point,
} from "../../component/feature";

export default function (props: VisualPoint) {
	return (
		<Fields
			type="visual-point"
			data={props}
			fields={{
				name: plain,
				description: plain,
				type: enumerated(),
				location: point,
			}}
		/>
	);
}
