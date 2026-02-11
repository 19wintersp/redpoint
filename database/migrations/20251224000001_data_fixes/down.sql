alter table Obstacle
	drop column designator,
	drop column location;

delete from InstrumentPoint;

alter table InstrumentPoint
	alter column designator type varchar(4);
