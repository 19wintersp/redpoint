update Airspace
	set designator = null
	where char_length(designator) > 16;

alter table Airspace
	alter column designator type varchar(16);
