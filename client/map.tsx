import * as mlgl from "maplibre-gl";
import type { Point } from "redpoint/api";
import {
	type Accessor,
	createContext,
	createEffect,
	createSignal,
	type ParentProps,
	useContext,
} from "solid-js";

import { type FeatureRef, type FeatureType, BASE_URL } from "./api";
import { useTheme } from "./theme";

export type MapStore = {
	activeLayers: Accessor<Set<LayerId>>;
	setLayerActive: (layer: LayerId, active: boolean) => void;
	isLayerVisible: (layer: LayerId) => boolean;

	selectedFeature: Accessor<FeatureRef | Point | null>;

	flyTo: (point: Point) => void;
	zoom: (delta: number) => void;
};

export const LAYER_IDS = [
	"surface-line",
	"aerodrome",
	"fir",
	"airspace-cas",
	"airspace-segregated",
	"airspace-rpz",
	"airspace-atz",
	"airspace-fra",
	"airspace-mz",
	"fix",
	"navaid",
	"obstacle",
	"route",
	"sigmet",
	"vrp",
] as const;
export type LayerId = (typeof LAYER_IDS)[number];

export const MapContext = createContext<MapStore>();

export type MapProps = ParentProps & { container: HTMLElement };

const getFeatureRef = (feature: mlgl.MapGeoJSONFeature): FeatureRef | null => {
	let id = feature.properties.id;
	let type = feature.sourceLayer;

	switch (feature.sourceLayer) {
		case "instrumentpoint":
			type = "instrument-point";
			break;
		case "navaidsystem":
			type = "navaid";
			break;
		case "routesegmentview":
			type = "route";
			break;
		case "sigmet":
			id = `${feature.properties.fir}/${feature.properties.series}`;
			break;
		case "visualpoint":
			type = "visual-point";
			break;
		case "fir":
			id = feature.properties.designator;
			break;
		case "aerodrome":
		case "airspace":
		case "obstacle":
			break;
		default:
			return null;
	}

	return {
		id,
		type: type as FeatureType,
	};
};

const FONT: string[] = ["Space Grotesk", "sans-serif"];
const LAYERS: Record<LayerId, mlgl.LayerSpecification[]> = {
	"surface-line": [
		{
			id: "motorway",
			type: "line",
			source: "base",
			"source-layer": "transportation",
			filter: [
				"all",
				["==", ["get", "class"], "motorway"],
				["!=", ["get", "ramp"], 1],
			],
			paint: {
				"line-color": "#8b5cf6",
				"line-width": 1,
			},
			minzoom: 6,
		},
		{
			id: "railway",
			type: "line",
			source: "base",
			"source-layer": "transportation",
			filter: [
				"all",
				["==", ["get", "class"], "rail"],
				["!", ["has", "service"]],
			],
			paint: {
				"line-color": "#8b5cf6",
				"line-width": 0.5,
			},
			minzoom: 6,
		},
		{
			id: "railway-crosshatch",
			type: "line",
			source: "base",
			"source-layer": "transportation",
			filter: [
				"all",
				["==", ["get", "class"], "rail"],
				["!", ["has", "service"]],
			],
			paint: {
				"line-color": "#8b5cf6",
				"line-width": 4,
				"line-dasharray": [0.5 / 4, 5],
			},
			minzoom: 6,
		},
	],
	aerodrome: [
		{
			id: "aerodrome",
			type: "circle",
			source: "data",
			"source-layer": "aerodrome",
			paint: {
				"circle-opacity": 0,
				"circle-radius": 3,
				"circle-stroke-color": "#10b981",
				"circle-stroke-width": 1,
			},
			minzoom: 6,
		},
		{
			id: "aerodrome-label",
			type: "symbol",
			source: "data",
			"source-layer": "aerodrome",
			layout: {
				"text-anchor": "top",
				"text-field": ["get", "icao"],
				"text-font": FONT,
				"text-offset": [0, 0.5],
				"text-size": 12,
			},
			paint: {
				"text-color": "#10b981",
			},
			minzoom: 7,
		},
		{
			id: "runway",
			type: "line",
			source: "data",
			"source-layer": "runway",
			paint: {
				"line-color": "#777",
			},
			minzoom: 9,
		},
		{
			id: "runway-label",
			type: "symbol",
			source: "data",
			"source-layer": "runway",
			layout: {
				"text-anchor": "top",
				"text-field": ["get", "designator"],
				"text-font": FONT,
				"text-rotate": ["get", "bearing"],
				"text-size": 12,
			},
			paint: {
				"text-color": "#777",
			},
			minzoom: 11,
		},
	],
	fir: [
		{
			id: "fir",
			type: "line",
			source: "data",
			"source-layer": "fir",
			paint: {
				"line-color": "#10b981",
			},
		},
		{
			id: "fir-dash",
			type: "line",
			source: "data",
			"source-layer": "fir",
			paint: {
				"line-color": "#10b981",
				"line-width": 3,
				"line-dasharray": [1 / 3, 5],
				"line-offset": 2,
			},
		},
	],
	"airspace-cas": [
		{
			id: "airspace-cas",
			type: "line",
			source: "data",
			"source-layer": "airspace",
			filter: ["in", ["get", "type"], "cta,oca,tma,ctr"],
			paint: {
				"line-color": [
					"match",
					["get", "class"],
					"a",
					"#d946ef",
					"b",
					"#a855f7",
					"c",
					"#8b5cf6",
					"d",
					"#6366f1",
					"#3b82f6",
				],
			},
			minzoom: 4,
		},
	],
	"airspace-segregated": [
		{
			id: "airspace-segregated",
			type: "line",
			source: "data",
			"source-layer": "airspace",
			filter: [
				"in",
				["get", "type"],
				"prohibited,restricted,danger,dangerous,tra,tra_g",
			],
			paint: {
				"line-color": [
					"match",
					["get", "type"],
					"restricted",
					"#f97316",
					"prohibited",
					"#f59e0b",
					"tra_g",
					"#06b6d4",
					"#f43f5e",
				],
			},
			minzoom: 4,
		},
	],
	"airspace-rpz": [
		{
			id: "airspace-rpz",
			type: "line",
			source: "data",
			"source-layer": "airspace",
			filter: ["in", ["get", "type"], "rpz"],
			paint: {
				"line-color": "#f43f5e",
				"line-dasharray": [2, 2],
			},
			minzoom: 4,
		},
	],
	"airspace-atz": [
		{
			id: "airspace-atz",
			type: "line",
			source: "data",
			"source-layer": "airspace",
			filter: ["in", ["get", "type"], "atz"],
			paint: {
				"line-color": "#3b82f6",
				"line-dasharray": [1, 1],
			},
			minzoom: 4,
		},
	],
	"airspace-fra": [
		{
			id: "airspace-fra",
			type: "line",
			source: "data",
			"source-layer": "airspace",
			filter: ["in", ["get", "type"], "fra,npz"],
			paint: {
				"line-color": [
					"case",
					["==", ["get", "type"], "npz"],
					"#f43f5e",
					"#10b981",
				],
			},
			minzoom: 4,
		},
	],
	"airspace-mz": [
		{
			id: "airspace-mz",
			type: "line",
			source: "data",
			"source-layer": "airspace",
			filter: ["in", ["get", "type"], "rmz,tmz"],
			paint: {
				"line-color": [
					"case",
					["==", ["get", "type"], "rmz"],
					"#6366f1",
					"#d946ef",
				],
			},
			minzoom: 4,
		},
		{
			id: "airspace-mz-inner",
			type: "line",
			source: "data",
			"source-layer": "airspace",
			filter: ["in", ["get", "type"], "rmz,tmz"],
			paint: {
				"line-color": [
					"case",
					["==", ["get", "type"], "rmz"],
					"#6366f1",
					"#d946ef",
				],
				"line-width": 3,
				"line-dasharray": [1, 2],
				"line-offset": 2,
			},
			minzoom: 4,
		},
	],
	fix: [
		{
			id: "fix",
			type: "circle",
			source: "data",
			"source-layer": "instrumentpoint",
			filter: ["all", ["get", "designated"], ["!", ["has", "navaid"]]],
			paint: {
				"circle-color": "#0ea5e9",
				"circle-radius": 2,
			},
			minzoom: 6,
		},
		{
			id: "fix-label",
			type: "symbol",
			source: "data",
			"source-layer": "instrumentpoint",
			filter: ["all", ["get", "designated"], ["!", ["has", "navaid"]]],
			layout: {
				"text-anchor": "top",
				"text-field": ["get", "designator"],
				"text-font": FONT,
				"text-offset": [0, 0.5],
				"text-size": 12,
			},
			paint: {
				"text-color": "#0ea5e9",
			},
			minzoom: 7,
		},
	],
	navaid: [
		{
			id: "navaid",
			type: "circle",
			source: "data",
			"source-layer": "navaidsystem",
			paint: {
				"circle-opacity": 0,
				"circle-radius": 3,
				"circle-stroke-width": 1,
				"circle-stroke-color": "#0ea5e9",
			},
			minzoom: 5,
		},
		{
			id: "navaid-label",
			type: "symbol",
			source: "data",
			"source-layer": "navaidsystem",
			layout: {
				"text-anchor": "top",
				"text-field": ["get", "designator"],
				"text-font": FONT,
				"text-offset": [0, 0.5],
				"text-size": 12,
			},
			paint: {
				"text-color": "#0ea5e9",
			},
			minzoom: 6,
		},
	],
	obstacle: [
		{
			id: "obstacle",
			type: "circle",
			source: "data",
			"source-layer": "obstacle",
			paint: {
				"circle-radius": 2,
				"circle-color": "#f97316",
			},
			minzoom: 9,
		},
		{
			id: "obstacle-label",
			type: "symbol",
			source: "data",
			"source-layer": "obstacle",
			layout: {
				"text-anchor": "bottom",
				"text-field": ["get", "elevation"],
				"text-font": FONT,
				"text-offset": [0, -0.5],
				"text-size": 12,
			},
			paint: {
				"text-color": "#f97316",
			},
			minzoom: 10,
		},
	],
	route: [
		{
			id: "route",
			type: "line",
			source: "data",
			"source-layer": "routesegmentview",
			paint: {
				"line-color": "#0ea5e9",
			},
			minzoom: 6,
		},
		{
			id: "route-label",
			type: "symbol",
			source: "data",
			"source-layer": "routesegmentview",
			layout: {
				"text-field": ["get", "designator"],
				"text-font": FONT,
				"text-offset": [0, 1],
				"text-size": 12,
				"symbol-placement": "line-center",
			},
			paint: {
				"text-color": "#0ea5e9",
			},
			minzoom: 7,
		},
	],
	sigmet: [
		{
			id: "sigmet",
			type: "fill",
			source: "data",
			"source-layer": "sigmet",
			paint: {
				"fill-color": "#f43f5e",
				"fill-opacity": 0.1,
			},
			maxzoom: 10,
		},
		{
			id: "sigmet-line",
			type: "line",
			source: "data",
			"source-layer": "sigmet",
			paint: {
				"line-color": "#f43f5e",
				"line-width": 2,
			},
			maxzoom: 10,
		},
	],
	vrp: [
		{
			id: "vrp",
			type: "circle",
			source: "data",
			"source-layer": "visualpoint",
			paint: {
				"circle-opacity": 0,
				"circle-radius": 3,
				"circle-stroke-width": 1,
				"circle-stroke-color": "#8b5cf6",
			},
			minzoom: 6,
		},
		{
			id: "vrp-label",
			type: "symbol",
			source: "data",
			"source-layer": "visualpoint",
			layout: {
				"text-anchor": "top",
				"text-field": ["get", "name"],
				"text-font": FONT,
				"text-offset": [0, 0.5],
				"text-size": 12,
			},
			paint: {
				"text-color": "#8b5cf6",
			},
			minzoom: 7,
		},
	],
};

export const MapProvider = (props: MapProps) => {
	const map = new mlgl.Map({
		attributionControl: false,
		center: [0, 55],
		container: props.container,
		minZoom: 3,
		zoom: 3,
		rollEnabled: false,
		dragRotate: false,
		doubleClickZoom: false,
	});

	map.setProjection({ type: "globe" });

	map.addSource("base", {
		type: "vector",
		url: "https://tiles.openfreemap.org/planet",
	});
	map.addSource("data", {
		type: "vector",
		tiles: [`${BASE_URL}tile/{z}/{x}/{y}`],
	});

	const getTheme = useTheme();

	createEffect(() => {
		const theme = getTheme();

		if (map.getLayer("water")) map.removeLayer("water");
		if (map.getLayer("base")) map.removeLayer("base");

		map.addLayer(
			{
				id: "water",
				type: "fill",
				source: "base",
				"source-layer": "water",
				paint: {
					"fill-color": theme.bg0,
				},
			},
			map.getLayersOrder()[0],
		);
		map.addLayer(
			{
				id: "base",
				type: "background",
				paint: {
					"background-color": theme.backdrop,
				},
			},
			map.getLayersOrder()[0],
		);
	});

	const [getLayers, setLayers] = createSignal<Set<LayerId>>(new Set(["fir"]));
	createEffect(() => {
		const layers = getLayers();

		map
			.getLayersOrder()
			.filter((layerId) => layerId !== "base" && layerId !== "water")
			.map((layerId) => map.removeLayer(layerId));

		LAYER_IDS.filter((layerId) => layers.has(layerId)).map((layerId) =>
			LAYERS[layerId].map((layer) => map.addLayer(layer)),
		);
	});

	const [getZoom, setZoom] = createSignal<number>(map.getZoom());
	map.on("moveend", () => setZoom(map.getZoom()));

	const [selectedFeature, setSelectedFeature] = createSignal<
		FeatureRef | Point | null
	>(null);

	Object.values(LAYERS)
		.flat()
		.filter((layer) => layer.type !== "background")
		.map((layer) =>
			map.on("click", layer.id, (event) => {
				const feature = event.features?.[0];
				if (!feature) return;

				setSelectedFeature(getFeatureRef(feature));
			}),
		);

	map.on("dblclick", (event) => setSelectedFeature({
		lat: event.lngLat.lat,
		lon: event.lngLat.lng,
	}));

	const store = {
		activeLayers: getLayers,
		setLayerActive: (layer: LayerId, active: boolean) =>
			setLayers((layers) => {
				layers = new Set(layers);
				if (active) layers.add(layer);
				else layers.delete(layer);
				return layers;
			}),
		isLayerVisible: (layer: LayerId) =>
			getZoom() >
			LAYERS[layer]
				.map((layer) => layer.minzoom ?? 0)
				.reduce((a, b) => Math.min(a, b)),
		flyTo: (point: Point) => {
			map.flyTo({
				center: [point.lon, point.lat],
				zoom: 10,
			});
		},
		selectedFeature,
		zoom: (delta: number) => {
			if (delta > 0) map.zoomIn();
			if (delta < 0) map.zoomOut();
		},
	};

	return (
		<MapContext.Provider value={store}>{props.children}</MapContext.Provider>
	);
};

export const useMap = (): MapStore => {
	const map = useContext(MapContext);
	if (!map) throw new Error("missing map context");

	return map;
};
