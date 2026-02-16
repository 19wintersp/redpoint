import type * as api from "redpoint/api";

export const BASE_URL = import.meta.env.VITE_REDPOINT_BASE_URL ?? `${location.origin}/`;

// feature

export type Sigmet = {
	fir: string;
	series: string;
	raw: string;
};

export type FeatureType = api.FeatureType | "sigmet";
export type FeatureRef = {
	type: FeatureType;
	id: string;
};
export type Feature = {
	aerodrome: api.Aerodrome;
	airspace: api.Airspace;
	fir: api.Fir;
	hold: api.Hold;
	"instrument-point": api.InstrumentPoint;
	navaid: api.Navaid;
	obstacle: api.Obstacle;
	procedure: api.Procedure;
	route: api.Route;
	"visual-point": api.VisualPoint;
	sigmet: Sigmet;
};
export type AnyFeature =
	| api.Aerodrome
	| api.Airspace
	| api.Fir
	| api.Hold
	| api.InstrumentPoint
	| api.Navaid
	| api.Obstacle
	| api.Procedure
	| api.Route
	| api.VisualPoint
	| ({
			feature: {
				id: string;
				type: "sigmet";
			};
	  } & Sigmet);

async function getFeatureImpl<T>(feature: FeatureRef): Promise<T> {
	const url = `${BASE_URL}api/feature/${feature.type}/${feature.id}`;
	return await fetch(url).then((res) => res.json());
}

export async function getFeature(feature: FeatureRef): Promise<AnyFeature> {
	if (feature.type === "sigmet") {
		const url = `${BASE_URL}api/meteo/sigmet/${feature.id}`;
		const [fir, series] = feature.id.split("/");
		return {
			feature: {
				id: feature.id,
				type: "sigmet",
			},
			fir,
			series,
			raw: await fetch(url).then((res) => res.text()),
		};
	} else {
		return await getFeatureImpl(feature);
	}
}

export async function getLocation(feature: FeatureRef): Promise<api.Point | null> {
	const data = await getFeature(feature);
	switch (data.feature.type) {
		case "aerodrome":
			return (data as api.Aerodrome).arp;
		case "instrument-point":
			return (data as api.InstrumentPoint).location;
		case "navaid":
			return (data as api.Navaid).location;
		case "obstacle":
			return (data as api.Obstacle).location;
		case "visual-point":
			return (data as api.VisualPoint).location;
		default:
			return null;
	}
}

// meteo

export async function getMetar(station: string): Promise<string> {
	const url = `${BASE_URL}api/meteo/metar/${station}`;
	return await fetch(url).then((res) => res.text());
}

export async function getTaf(station: string): Promise<string> {
	const url = `${BASE_URL}api/meteo/taf/${station}`;
	return await fetch(url).then((res) => res.text());
}

export async function getSigmet(fir: string, serial: string): Promise<string> {
	const url = `${BASE_URL}api/meteo/sigmet/${fir}/${serial}`;
	return await fetch(url).then((res) => res.text());
}

// search

export type SearchQuery =
	| TextQuery
	| LocationQuery
	| (TextQuery & LocationQuery);
export type TextQuery = {
	query: string;
};
export type LocationQuery = {
	lat: number;
	lon: number;
	radius: number;
};

export async function search(query: SearchQuery): Promise<api.Feature[]> {
	const queryString: string[] = [];

	if ("query" in query) {
		queryString.push(`q=${encodeURIComponent(query.query)}`);
	}

	if ("radius" in query) {
		queryString.push(`lat=${query.lat}`);
		queryString.push(`lon=${query.lon}`);
		queryString.push(`radius=${query.radius}`);
	}

	const url = `${BASE_URL}api/search?${queryString.join("&")}`;
	return await fetch(url).then((res) => res.json());
}

// source

let cachedSources: Source[] | null = null;

export type Source = {
	id: string;
	name: string;
	imported: Date | null;
	state: api.JobState | null;
	deleted?: boolean;
};

export function removeCachedSource(id: string) {
	const i = cachedSources?.findIndex((source) => source.id === id);
	if (i) cachedSources?.splice(i, 1);
}

export async function getSources(): Promise<Source[]> {
	if (cachedSources?.every((source) => !source.state)) return cachedSources;

	const pending = (cachedSources ?? []).filter((source) => source.state);

	const response = await fetch(`${BASE_URL}api/source`);
	const sources: api.Source[] = await response.json();

	const jobStates: api.JobState[] = await Promise.all(
		pending.map(({ id, state, deleted }) =>
			state === "failure" || deleted
				? state
				: fetch(`${BASE_URL}api/job/${id}`).then((res) => res.json()),
		),
	);

	const newPending: Source[] = jobStates
		.map((state, i) => {
			if (state !== "pending" && !pending[i].deleted) {
				fetch(`${BASE_URL}api/job/${pending[i].id}`, { method: "DELETE" });
				pending[i].deleted = true;
			}

			if (state === "success") {
				return null;
			} else {
				return { ...pending[i], state };
			}
		})
		.filter((source) => source !== null);
	const newSources: Source[] = sources.map((source) => ({
		id: source.id,
		name: source.description,
		imported: source.created ? new Date(source.created * 1000) : null,
		state: null,
	}));

	cachedSources = newSources.concat(newPending);
	return cachedSources;
}

export async function deleteSource(id: string): Promise<void> {
	const response = await fetch(`${BASE_URL}api/source/${id}`, {
		method: "DELETE",
	});

	if (response.ok) removeCachedSource(id);
}

export async function createSource(
	importer: api.Importer,
	file: File,
): Promise<void> {
	const data = new FormData();
	data.append("importer", importer);
	data.append("file", file);

	const response = await fetch(`${BASE_URL}api/source`, {
		method: "POST",
		body: data,
	});

	if (response.ok) {
		const id = await response.text();
		cachedSources = (cachedSources ?? []).concat([
			{
				id,
				name: file.name,
				imported: null,
				state: "pending",
			},
		]);
	}
}
