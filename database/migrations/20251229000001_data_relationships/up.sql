alter table RouteSegment
	drop constraint routesegment_start_point_fkey,
	add constraint routesegment_start_point_fkey
		foreign key (start_point) references InstrumentPoint (id) on delete cascade,
	alter column start_point set not null,
	drop constraint routesegment_end_point_fkey,
	add constraint routesegment_end_point_fkey
		foreign key (end_point) references InstrumentPoint (id) on delete cascade,
	alter column end_point set not null;
