create view RouteSegmentView as
	select
		Route.id as id,
		designator,
		centreline,
		unidirectional,
		degrees(ST_Azimuth(ST_StartPoint(centreline), ST_EndPoint(centreline)))
		from RouteSegment
		join Route on Route.id = RouteSegment.route;
