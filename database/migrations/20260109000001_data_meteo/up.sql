create table Metar (
	-- ICAO 4-letter issuing station designator
	station char(4) primary key,
	-- Raw METAR content
	raw text not null,
	-- Time of observation/issue
	observed timestamp
);

create table Taf (
	-- ICAO 4-letter issuing station designator
	station char(4) primary key,
	-- Raw TAF content
	raw text not null,
	-- Time of forecast/issue
	issued timestamp,
	-- Validity time range
	valid_from timestamp,
	valid_to timestamp
);

create table Sigmet (
	-- ICAO 4-letter FIR designator
	fir char(4) not null,
	-- Series identifier
	series varchar(4) not null,
	-- Raw SIGMET content
	raw text not null,
	-- Phenomenon, eg. "SEV ICE"
	hazard varchar(16) not null,
	-- Covered geometry: can be linestring, polygon, or multipolygon
	geometry geometry(geometry, 4326) not null,
	-- Temporal bounds
	valid_from timestamp,
	valid_to timestamp,
	primary key (fir, series)
);
