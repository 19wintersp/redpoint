create type DistanceUnit as enum (
	'ft', -- Foot
	'm',  -- Metre
	'nm', -- Nautical mile
	'sm'  -- Statute mile
);

create type Distance as (
	value real,
	unit DistanceUnit
);

-- Convert a Distance value to the equivalent in metres
create function DistanceToSi(Distance) returns real as $$
	select $1.value * metres
		from (values
			('ft', 0.3048),
			('m',  1),
			('nm', 1852),
			('sm', 1609.344)
		)
		as t (unit, metres)
		where unit::DistanceUnit = $1.unit;
$$ language sql;

create type SpeedUnit as enum (
	'knot', -- Knots
	'mach'  -- Fraction of local speed of sound
);

create type Speed as (
	value real,
	unit SpeedUnit
);

-- Convert a Speed value to a (rough) equivalent in metres per second
create function SpeedToSi(Speed) returns real as $$
	select $1.value * mps
		from (values
			('knot', 0.514444),
			('mach', 315) -- Approximation based on typical calibrated altitude
		)
		as t (unit, mps)
		where unit::SpeedUnit = $1.unit;
$$ language sql;

create type VerticalDatum as enum (
	'sfc', -- Height above ground level (AGL/QFE)
	'msl', -- Height above mean sea level (AMSL/QNH)
	'w84', -- Height above the reference ellipsoid
	'std'  -- Height at standard pressure
);

create type Altitude as (
	distance Distance,
	datum VerticalDatum
);

-- A null value shall assume civil operations
create type MilitaryStatus as enum (
	'military', -- Military operations only
	'joint',    -- Joint civil-military use
	'other'
);

create type AerodromeType as enum (
	'ad', -- Fixed-wing operations only
	'ah', -- Fixed-wing and rotary-wing operations
	'hp', -- Rotary-wing operations only
	'ls', -- Landing site
	'other'
);

create table Aerodrome (
	id uuid primary key default (gen_random_uuid()),
	-- ICAO four-letter designator, if assigned
	icao char(4),
	-- IATA three-letter airport code, if assigned
	iata char(3),
	-- Human-readable name of the aerodrome
	name text,
	-- Type of the aerodrome
	type AerodromeType not null,
	-- Whether this aerodrome is for private use only
	private boolean,
	-- Whether this aerodrome is for military use
	military MilitaryStatus,
	-- Reference elevation, expressed as a distance AMSL
	elevation Distance,
	-- Whether this aerodrome is abandoned
	abandoned boolean,
	-- Location of the aerodrome reference point
	arp geometry(point, 4326) not null,
	source uuid references Source (id) on delete cascade
);

create table Runway (
	id uuid primary key default (gen_random_uuid()),
	-- Aerodrome using this runway
	aerodrome uuid references Aerodrome (id) on delete cascade,
	-- Designator for the runway
	designator varchar(4) not null,
	-- Direction of the runway, expressed as degrees east of grid north
	bearing real,
	-- Available paved dimensions of the runway
	length distance,
	width distance,
	-- Representation of the centreline of the runway, for mapping
	centreline geometry(linestring, 4326) not null,
	source uuid references Source (id) on delete cascade
);

create type NavaidType as enum (
	'dme',       -- Distance measuring equipment (ground transponder)
	'glidepath', -- ILS glidepath
	'localiser', -- ILS localiser
	'marker',    -- Marker beacon
	'ndb',       -- Non-directional beacon
	'tacan',     -- Tactical air navigation system
	'vor',       -- VHF omnidirectional ranging beacon
	'other'
);

-- This is a link type to associate co-located navaid equipment
create table NavaidSystem (
	id uuid primary key default (gen_random_uuid()),
	-- Identifier transmitted by the navaid, or otherwise assigned to it,
	-- excluding hyphens or spaces.
	designator varchar(4) not null,
	-- Human-readable long name of the navaid
	name text,
	source uuid references Source (id) on delete cascade
);

create table Navaid(
	id uuid primary key default (gen_random_uuid()),
	-- Type of the navaid
	type NavaidType not null,
	-- System which this navaid forms a part of
	system uuid references NavaidSystem (id) on delete cascade not null,
	-- Textual representation of the channel of the navaid
	channel varchar(8),
	-- Angle specific to the navaid, expressed in degrees
	angle real,
	-- Distance specific to the navaid
	distance Distance,
	-- Nominal location of the navaid
	location geometry(point, 4326) not null
);

create type VisualPointType as enum (
	'vrp',   -- Designated visual reference point
	'light', -- Aeronautical ground light
	'other'
);

create table VisualPoint (
	id uuid primary key default (gen_random_uuid()),
	-- Human-readable name of the point
	name text not null,
	-- Human-readable description of the visual feature
	description text,
	-- Type of the point
	type VisualPointType not null,
	-- Nominal location of the point
	location geometry(point, 4326) not null,
	source uuid references Source (id) on delete cascade
);

create table InstrumentPoint (
	id uuid primary key default (gen_random_uuid()),
	-- Identifier for the point
	designator varchar(4) not null,
	-- Whether this point is actually designated
	designated boolean not null,
	-- If the point is defined by an ARP, the aerodrome
	aerodrome uuid references Aerodrome (id) on delete set null,
	-- If the point is defined by a runway threshold, the runway
	threshold uuid references Runway (id) on delete set null,
	-- If the point is defined by a navaid or group thereof, the navaid system
	navaid uuid references NavaidSystem (id) on delete set null,
	-- Nominal location of the point
	location geometry(point, 4326) not null,
	source uuid references Source (id) on delete cascade
);

create table Obstacle (
	id uuid primary key default (gen_random_uuid()),
	-- Systemised by otherwise unspecified identifier for the type of obstacle
	type varchar(32),
	-- Whether the obstacle is lit
	lighted boolean,
	-- Whether the obstacled consists of a group of many vertical structures
	multiple boolean,
	-- Elevation of the apex of the obstacle AMSL
	elevation Distance,
	source uuid references Source (id) on delete cascade
);

create type AirspaceType as enum (
	'fir',        -- Flight information region
	'uir',        -- Upper flight information region
	'cta',        -- Control area
	'oca',        -- Oceanic control area
	'uta',        -- Upper control area
	'tma',        -- Terminal manoeuvring area
	'ctr',        -- Control zone
	'ota',        -- Oceanic transition area
	'sector',     -- ATC sector
	'tsa',        -- FUA: temporary segregated area
	'cba',        -- FUA: cross-border area
	'rca',        -- FUA: reduced-coordination area
	'prohibited', -- Prohibited area
	'restricted', -- Restricted area
	'danger',     -- Danger area
	'adiz',       -- Air defence identification zone
	'dangerous',  -- Dangerous area not designated as a danger area
	'asr',        -- Altimeter setting region
	'atz',        -- Aerodrome traffic zone
	'aiaa',       -- Area of intense aerial activity
	'fbz',        -- Flight planning buffer zone
	'fra',        -- Free-route airspace
	'frz',        -- Flight restriction zone (for drones)
	'lfz',        -- Military low-flying zone
	'npz',        -- Non-standard flight planning zone
	'osa',        -- Offshore safety area
	'refuelling', -- Air-to-air refuelling area
	'rmz',        -- Radio mandatory zone
	'rpz',        -- Runway protection zone (for drones)
	'tmz',        -- Transponder mandatory zone
	'tra',        -- Temporary reserved area
	'tra_g',      -- Temporary reserved area (gliding)
	'other'
);

create type AirspaceClass as enum (
	'a',
	'b',
	'c',
	'd',
	'e',
	'f',
	'g',
	'other'
);

create table Airspace (
	id uuid primary key default (gen_random_uuid()),
	-- Type of the airspace
	type AirspaceType not null,
	-- Coded designator for the airspace
	designator varchar(10),
	-- Human-readable name for the airspace
	name text,
	-- Whether this airspace is for military use
	military MilitaryStatus,
	-- Vertical bounds
	upper_limit Altitude,
	lower_limit Altitude,
	maximum_limit Altitude,
	minimum_limit Altitude,
	-- Whether this airspace is conditionally activated, and not permanent
	conditional boolean,
	-- ICAO class of the airspace, if applicable
	class AirspaceClass,
	-- Projection of the nominal horizontal extent of the airspace on the Earth's
	-- surface
	area geometry(polygon, 4326) not null,
	source uuid references Source (id) on delete cascade
);

create type RouteType as enum (
	'ats', -- En-route ATS route
	'nat', -- North Atlantic Track
	'other'
);

create table Route (
	id uuid primary key default (gen_random_uuid()),
	-- Type of the route
	type RouteType not null,
	-- Coded designator for the route
	designator varchar(8) not null,
	-- Whether this route is for military use
	military MilitaryStatus,
	source uuid references Source (id) on delete cascade
);

create table RouteSegment (
	id uuid primary key default (gen_random_uuid()),
	-- Route formed by this segment
	route uuid references Route (id) on delete cascade not null,
	-- Vertical bounds
	upper_limit Altitude,
	lower_limit Altitude,
	-- Required navigational performance, expressed in nmi
	rnp real,
	-- Whether this route is conditionally activated, and not permanent
	conditional boolean,
	-- Start and end points
	start_point uuid references InstrumentPoint (id) on delete set null,
	end_point uuid references InstrumentPoint (id) on delete set null,
	-- ATC reporting requirements
	report_start boolean,
	report_end boolean,
	-- Whether this route can only be traversed from the start to end point
	unidirectional boolean,
	-- Nominal centreline of the segment, for mapping
	centreline geometry(linestring, 4326) not null
);

create type ProcedureType as enum (
	'approach', -- Instrument approach procedure
	'arrival',  -- Standard instrument arrival
	'departure' -- Standard instrument departure
);

create type TransitionType as enum (
	'runway',     -- SID/STAR: runway transition
	'common',     -- Common route
	'en-route',   -- SID/STAR: en-route transition
	'approach',   -- IAP: transition to approach
	'final',      -- IAP: final transition
	'missed',     -- IAP: missed approach
	'engine-out', -- SID: engine-out route
	'other'
);

create table Procedure (
	id uuid primary key default (gen_random_uuid()),
	-- Coded designator for the procedure
	designator varchar(32) not null,
	-- Type of this procedure
	type ProcedureType not null,
	-- Human-readable instructions for this procedure
	instruction text,
	-- Most restrictive required navigational performance, expressed in nmi
	rnp real,
	-- Aerodrome served by this procedure
	aerodrome uuid references Aerodrome (id) on delete set null,
	source uuid references Source (id) on delete cascade
);

create table ProcedureTransition (
	id uuid primary key default (gen_random_uuid()),
	-- Procedure formed by this transition
	procedure uuid references Procedure (id) on delete cascade not null,
	-- ARINC designator for the transition
	designator varchar(5),
	-- Type of this transition
	type TransitionType not null,
	-- Human-readable instructions for this transition
	instruction text,
	-- Nominal centreline of the transition, for mapping
	centreline geometry(linestring, 4326) not null
);

create table ProcedureRunway (
	procedure uuid references Procedure (id) on delete cascade not null,
	runway uuid references Runway (id) on delete cascade not null,
	primary key (procedure, runway)
);

create type TurnDirection as enum (
	'left',
	'right',
	'other'
);

create table Hold (
	id uuid primary key default (gen_random_uuid()),
	-- Holding fix about which this hold is based
	point uuid references InstrumentPoint (id) on delete cascade not null,
	-- Inbound course to the holding fix, in degrees true
	inbound_course real not null,
	-- Turn direction of the hold
	turn_direction TurnDirection not null,
	-- Outbound course length as distance or minutes
	length_distance Distance,
	length_time real,
	-- Vertical bounds
	upper_limit Altitude,
	lower_limit Altitude,
	-- Speed limit
	speed_limit Speed,
	-- Human-readable special instructions for this hold
	instruction text,
	source uuid references Source (id) on delete cascade
);

create type UnitType as enum (
	'area',           -- Area control centre
	'aerodrome',      -- Aerodrome control
	'approach',       -- Approach control
	'atsu',           -- Other ATSU
	'meteorological', -- Meteorological office
	'military',       -- Military unit
	'other'
);

create type ServiceType as enum (
	'atm',         -- Air traffic management
	'ground',      -- Ground-servicing
	'rescue',      -- Search and rescue
	'area',        -- En-route area control
	'upper',       -- Upper en-route area control
	'oceanic',     -- Oceanic en-route area control
	'approach',    -- Approach control
	'aerodrome',   -- Aerodrome control
	'advisory',    -- Other advisory services
	'afis',        -- Aerodrome flight information service
	'atis',        -- Automated terminal information service
	'fis',         -- Other flight information service
	'briefing',    -- Pre-/pos- flight briefing service
	'information', -- Other information service
	'other'
);

create table Unit (
	id uuid primary key default (gen_random_uuid()),
	-- Human-readable name for this unit
	name text,
	-- Coded designator for this unit, if assigned
	designator varchar(12),
	-- Type of this unit
	type UnitType not null,
	-- Whether this unit is military-operated
	military MilitaryStatus,
	-- Aerodrome at which this unit is based
	aerodrome uuid references Aerodrome (id) on delete set null,
	source uuid references Source (id) on delete cascade
);

create table Service (
	id uuid primary key default (gen_random_uuid()),
	-- Human-readable name for this service
	name text,
	-- Unit providing the service
	unit uuid references Unit (id) on delete set null,
	-- Radio callsign for the service
	callsign text,
	-- Type of service provided
	type ServiceType not null,
	source uuid references Source (id) on delete cascade
);

create type RadioChannelType as enum (
	'hf',  -- High frequency
	'vhf', -- Very high frequency
	'uhf', -- Ultra high frequency
	'other'
);

create table ServiceRadioChannel (
	id uuid primary key default (gen_random_uuid()),
	-- Service using this radio channel
	service uuid references Service (id) on delete cascade not null,
	-- Type of this radio channel
	type RadioChannelType not null,
	-- Radio channel identifier
	channel varchar(8) not null
);

create table ServiceAerodrome (
	service uuid references Service (id) on delete cascade not null,
	aerodrome uuid references Aerodrome (id) on delete cascade not null,
	primary key (service, aerodrome)
);

create table ServiceAirspace (
	service uuid references Service (id) on delete cascade not null,
	airspace uuid references Airspace (id) on delete cascade not null,
	primary key (service, airspace)
);

create table Fir (
	-- ICAO 4-letter designator
	designator char(4) primary key,
	-- Human-readable name
	name varchar(32) not null,
	-- Horizontal projection of the FIR
	area geometry(multipolygon, 4326) not null,
	source uuid references Source (id) on delete cascade
);
