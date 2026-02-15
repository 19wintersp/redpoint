import type { Sigmet } from "../../../api";
import { Fields, plain } from "../../component/feature";

export default function (props: Sigmet) {
	return (
		<Fields
			type="sigmet"
			data={props}
			fields={{
				fir: plain,
				series: plain,
				raw: plain,
			}}
		/>
	);
}
