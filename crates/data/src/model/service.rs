use crate::Connection;
use crate::model::{Aerodrome, Airspace, Source, Unit};
use crate::schema::{
	service, serviceaerodrome, serviceairspace, serviceradiochannel, sql_types,
};

use diesel::deserialize::FromSqlRow;
use diesel::expression::AsExpression;
use diesel::pg::Pg;
use diesel::prelude::*;

use diesel_async::RunQueryDsl;

use diesel_derive_composite::Composite;

use tracing::instrument;

use uuid::Uuid;

#[derive(
	Clone,
	Copy,
	Debug,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Composite,
	FromSqlRow,
	AsExpression,
)]
#[diesel(sql_type = sql_types::Servicetype)]
pub enum ServiceType {
	Atm,
	Ground,
	Rescue,
	Area,
	Upper,
	Oceanic,
	Approach,
	Aerodrome,
	Advisory,
	Afis,
	Atis,
	Fis,
	Briefing,
	Information,
	Other,
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = service,
	belongs_to(Unit, foreign_key = unit),
	belongs_to(Source, foreign_key = source),
	check_for_backend(Pg),
)]
pub struct Service {
	pub id: Uuid,
	pub name: Option<String>,
	pub unit: Option<Uuid>,
	pub callsign: Option<String>,
	#[diesel(column_name = "type_")]
	pub kind: ServiceType,
	pub source: Option<Uuid>,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = service, check_for_backend(Pg))]
pub struct NewService<'a> {
	pub id: Option<Uuid>,
	pub name: Option<&'a str>,
	pub unit: Option<Uuid>,
	pub callsign: Option<&'a str>,
	#[diesel(column_name = "type_")]
	pub kind: ServiceType,
	pub source: Option<Uuid>,
}

impl NewService<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Service> {
		diesel::insert_into(service::table)
			.values(self)
			.returning(Service::as_returning())
			.get_result(&mut conn)
			.await
	}
}

#[derive(
	Clone,
	Copy,
	Debug,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Composite,
	FromSqlRow,
	AsExpression,
)]
#[diesel(sql_type = sql_types::Radiochanneltype)]
pub enum RadioChannelType {
	Hf,
	Vhf,
	Uhf,
	Other,
}

#[derive(
	Clone, Debug, PartialEq, Identifiable, Queryable, Selectable, Associations,
)]
#[diesel(
	table_name = serviceradiochannel,
	belongs_to(Service, foreign_key = service),
	check_for_backend(Pg),
)]
pub struct ServiceRadioChannel {
	pub id: Uuid,
	pub service: Uuid,
	#[diesel(column_name = "type_")]
	pub kind: RadioChannelType,
	pub channel: String,
}

#[derive(Clone, Debug, Insertable, AsChangeset)]
#[diesel(table_name = serviceradiochannel, check_for_backend(Pg))]
pub struct NewServiceRadioChannel<'a> {
	pub id: Option<Uuid>,
	pub service: Uuid,
	#[diesel(column_name = "type_")]
	pub kind: RadioChannelType,
	pub channel: &'a str,
}

impl NewServiceRadioChannel<'_> {
	#[instrument(skip(conn))]
	pub async fn insert(
		&self,
		mut conn: &Connection,
	) -> QueryResult<ServiceRadioChannel> {
		diesel::insert_into(serviceradiochannel::table)
			.values(self)
			.returning(ServiceRadioChannel::as_returning())
			.get_result(&mut conn)
			.await
	}
}

#[derive(
	Clone,
	Copy,
	Debug,
	PartialEq,
	Identifiable,
	Queryable,
	Selectable,
	Associations,
	Insertable,
)]
#[diesel(
	table_name = serviceaerodrome,
	belongs_to(Service, foreign_key = service),
	belongs_to(Aerodrome, foreign_key = aerodrome),
	primary_key(service, aerodrome),
	check_for_backend(Pg),
)]
pub struct ServiceAerodrome {
	pub service: Uuid,
	pub aerodrome: Uuid,
}

impl ServiceAerodrome {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Self> {
		diesel::insert_into(serviceaerodrome::table)
			.values(self)
			.returning(Self::as_returning())
			.get_result(&mut conn)
			.await
	}
}

#[derive(
	Clone,
	Copy,
	Debug,
	PartialEq,
	Identifiable,
	Queryable,
	Selectable,
	Associations,
	Insertable,
)]
#[diesel(
	table_name = serviceairspace,
	belongs_to(Service, foreign_key = service),
	belongs_to(Airspace, foreign_key = airspace),
	primary_key(service, airspace),
	check_for_backend(Pg),
)]
pub struct ServiceAirspace {
	pub service: Uuid,
	pub airspace: Uuid,
}

impl ServiceAirspace {
	#[instrument(skip(conn))]
	pub async fn insert(&self, mut conn: &Connection) -> QueryResult<Self> {
		diesel::insert_into(serviceairspace::table)
			.values(self)
			.returning(Self::as_returning())
			.get_result(&mut conn)
			.await
	}
}
