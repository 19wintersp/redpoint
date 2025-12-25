alter table Obstacle
	drop column designator,
	drop column location;

alter table InstrumentPoint
	alter column designator type varchar(4);
