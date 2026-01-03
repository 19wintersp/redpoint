alter table RouteSegment
	alter column start_point drop not null,
	drop constraint routesegment_start_point_fkey,
	add constraint routesegment_start_point_fkey
		foreign key (start_point) references InstrumentPoint (id) on delete set null,
	alter column end_point drop not null,
	drop constraint routesegment_end_point_fkey,
	add constraint routesegment_end_point_fkey
		foreign key (end_point) references InstrumentPoint (id) on delete set null;
