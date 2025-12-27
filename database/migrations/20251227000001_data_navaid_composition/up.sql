create table NavaidSystemComponent (
	system uuid references NavaidSystem (id) on delete cascade not null,
	navaid uuid references Navaid (id) on delete cascade not null,
	primary key (system, navaid)
);

delete from NavaidSystem;

alter table NavaidSystem
	-- Nominal location of the combined navaid system
	add column location geometry(point, 4326);

alter table Navaid
	drop column system,
	-- Identifier transmitted by the navaid, if different from the overall system
	add column designator varchar(4),
	add column source uuid references Source (id) on delete cascade;
