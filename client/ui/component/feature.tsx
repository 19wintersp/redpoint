import type { FluentVariable } from "@fluent/bundle";
import type { AirspaceVerticalLimit, Feature } from "redpoint/api";
import { For, type JSX, type ParentProps, Show } from "solid-js";

import { getLocation } from "../../api";
import { useContext } from "../../context";
import { useTranslation } from "../../lang";
import { useMap } from "../../map";
import Altitude from "./Altitude";
import Distance from "./Distance";
import Point from "./Point";
import Speed from "./Speed";

const flyToAction = () => {
	const { setActiveFeature } = useContext();
	const map = useMap();

	return (feature: Feature) => {
		setActiveFeature(feature);
		getLocation(feature).then((location) => location && map.flyTo(location));
	};
};

const FeatureTile = (feature: Feature) => {
	const { t } = useTranslation();
	return (
		<div class="feature-ref">
			<div class="feature-field-key">{t(`feature-${feature.type}`)}</div>
			<div>{feature.title}</div>
		</div>
	);
};

export type FieldProps = {
	type: string;
	field: string;
	value: any;
};

export const Field = (props: FieldProps & ParentProps) => {
	const { t } = useTranslation();

	return (
		<>
			<span class="feature-field-key">
				{t(`feature-${props.type}-${props.field}`)}
			</span>
			<span class="feature-field-value">{props.children}</span>
		</>
	);
};

export type FieldsProps = {
	type: string;
	title?: boolean | string;
	data: Record<string, any>;
	fields: Record<string, (value: FieldProps) => any>;
};

export const Fields = (props: FieldsProps) => {
	const { t } = useTranslation();

	return (
		<div class="feature-data" style={{ "--n": 2 }}>
			<Show when={props.title}>
				<h2>
					{typeof props.title === "string"
						? t(props.title)
						: t(`feature-${props.type}`)}
				</h2>
			</Show>

			<For each={Object.entries(props.fields)}>
				{([field, display]) => {
					if (props.data[field])
						return (
							<Field type={props.type} field={field} value={props.data[field]}>
								{display({
									type: props.type,
									field,
									value: props.data[field],
								})}
							</Field>
						);
				}}
			</For>
		</div>
	);
};

export type TableProps = {
	type: string;
	rows: Record<string, any>[];
	noHeader?: boolean;
	fields: Record<string, (value: FieldProps) => any>;
};

export const Table = (props: TableProps) => {
	const { t } = useTranslation();

	return (
		<div
			class="feature-data feature-table"
			classList={{
				empty: props.rows.length === 0,
			}}
			style={{
				"--n": Object.keys(props.fields).length,
			}}
		>
			<h2>{t(`feature-${props.type}`)}</h2>

			<Show when={!props.noHeader}>
				<For each={Object.keys(props.fields)}>
					{(field) => (
						<span class="feature-table-head">
							{t(`feature-${props.type}-${field}`)}
						</span>
					)}
				</For>
			</Show>

			<For each={props.rows}>
				{(row) => (
					<For each={Object.entries(props.fields)}>
						{([field, display]) => (
							<span>
								{row[field]
									? display({ type: props.type, field, value: row[field] })
									: ""}
							</span>
						)}
					</For>
				)}
			</For>
		</div>
	);
};

export type FeaturesProps = {
	titleKey?: string;
	features: Feature[];
};

export const Features = (props: FeaturesProps) => {
	const { t } = useTranslation();
	const flyTo = flyToAction();

	return (
		<Show when={props.features.length > 0}>
			<div class="feature-data feature-features">
				<Show when={props.titleKey}>
					<h2>{t(props.titleKey!)}</h2>
				</Show>

				<For each={props.features}>
					{(feature) => (
						<>
							<FeatureTile {...feature} />
							<button type="button" onClick={() => flyTo(feature)}>
								{t("feature-open")}
							</button>
						</>
					)}
				</For>
			</div>
		</Show>
	);
};

export const plain = (props: FieldProps) => props.value;
export const enumerated = (otherPrefix?: string) => (props: FieldProps) => {
	const { t } = useTranslation();
	const prefix = otherPrefix ?? `feature-${props.type}-${props.field}-`;

	return props.value === "other" || props.value === null
		? t("feature-other")
		: t(`${prefix}${props.value}`);
};
export const translated =
	(otherKey?: string, extras?: Record<string, FluentVariable>) =>
	(props: FieldProps) => {
		const { t } = useTranslation();
		const key = otherKey ?? `feature-${props.type}-${props.field}-value`;

		return t(key, { ...extras, value: props.value });
	};
const mapped = (map: (value: any) => JSX.Element) => (props: FieldProps) =>
	map(props.value);

export const feature = (props: FieldProps) => {
	const flyTo = flyToAction();

	const feature = () => props.value as Feature;

	return (
		<button type="button" onClick={() => flyTo(feature())}>
			<FeatureTile {...feature()} />
		</button>
	);
};

export const bool = enumerated("feature-");
export const distance = mapped(Distance);
export const altitude = mapped(Altitude);
export const speed = mapped(Speed);
export const point = mapped(Point);
export const limit = mapped((limit: AirspaceVerticalLimit) =>
	Altitude(limit.limit),
);
