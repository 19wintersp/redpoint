delete from Navaid;

alter table Navaid
	add column system uuid references NavaidSystem (id) on delete cascade not null,
	drop column designator,
	drop column source;

alter table NavaidSystem
	drop column location;

drop table NavaidSystemComponent;
