-- Mistakenly created as varchar(4); needs to be <=5
alter table InstrumentPoint
	alter column designator type varchar(5);

alter table Obstacle
	-- Designator for the obstacle in unspecified format
	add column designator varchar(32),
	-- Nominal location of the obstacle
	add column location geometry(point, 4326) not null;
