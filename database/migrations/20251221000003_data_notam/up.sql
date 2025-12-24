create table NotamSource (
	id uuid primary key default (gen_random_uuid()),
	-- ICAO location designator for the NOTAMs to be fetched, if applicable
	location char(4),
	-- Time at which the NOTAMs associated with this source were fetched
	fetched timestamp not null
);

create table Notam (
	-- Primary issuing FIR; this is not necessarily an actual FIR
	issuer char(4) not null default ('ZZZZ'),
	-- NOTAM number
	number char(8) not null,
	-- Published boundary times
	start_time timestamp,
	end_time timestamp,
	-- Location indicators as specified in "A)" field
	locations text not null,
	-- Coordinates of NOTAM
	centre geometry(point, 4326) not null,
	-- Radius of NOTAM, expressed in nautical miles
	radius smallint not null,
	-- Full ICAO-format contents of NOTAM
	formatted text not null,
	source uuid references NotamSource (id) on delete cascade not null,
	primary key (issuer, number)
);
