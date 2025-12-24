create table PreferredRoute (
	id uuid primary key default (gen_random_uuid()),
	-- Termini of the route
	start_point varchar(5) not null,
	end_point varchar(5) not null,
	-- Content of the route, in ICAO-like format
	route text not null,
	-- Vertical plannable bounds
	upper_limit Altitude,
	lower_limit Altitude,
	-- Human-readable description of the route
	description text,
	source uuid references Source (id) on delete cascade
);
