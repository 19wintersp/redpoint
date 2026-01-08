-- Generates a small circle arc from a centre point, radius, and two bearings:
-- 1. centre
-- 2. radius / m
-- 3. start angle / °
-- 4. end angle / °
select
	ST_MakeLine(
		ST_Project(
			$1::geography,
			$2,
			radians($3 + (0.01 + 0.98 * t / samples) * ($4 - $3))
		)::geometry
	) as arc
	from
		(select ceil(abs($4 - $3) / 5.0)::integer) as _ (samples),
		generate_series(0, samples) as t;
