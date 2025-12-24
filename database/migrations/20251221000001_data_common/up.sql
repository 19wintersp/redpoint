-- Load PostGIS extension
create extension if not exists postgis;

create table Source (
	id uuid primary key default (gen_random_uuid()),
	-- Human-readable description of the data source, such as a filename
	source text not null,
	-- Time at which the source was created
	created timestamp
);
