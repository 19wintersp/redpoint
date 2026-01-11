// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "aerodrometype"))]
    pub struct Aerodrometype;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "airspaceclass"))]
    pub struct Airspaceclass;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "airspacetype"))]
    pub struct Airspacetype;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "altitude"))]
    pub struct Altitude;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "distance"))]
    pub struct Distance;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "militarystatus"))]
    pub struct Militarystatus;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "navaidtype"))]
    pub struct Navaidtype;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "proceduretype"))]
    pub struct Proceduretype;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "radiochanneltype"))]
    pub struct Radiochanneltype;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "routetype"))]
    pub struct Routetype;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "servicetype"))]
    pub struct Servicetype;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "speed"))]
    pub struct Speed;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "transitiontype"))]
    pub struct Transitiontype;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "turndirection"))]
    pub struct Turndirection;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "unittype"))]
    pub struct Unittype;

    #[derive(Clone, Copy, diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "visualpointtype"))]
    pub struct Visualpointtype;
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Aerodrometype;
    use super::sql_types::Militarystatus;
    use super::sql_types::Distance;

    aerodrome (id) {
        id -> Uuid,
        #[max_length = 4]
        icao -> Nullable<Bpchar>,
        #[max_length = 3]
        iata -> Nullable<Bpchar>,
        name -> Nullable<Text>,
        #[sql_name = "type"]
        type_ -> Aerodrometype,
        private -> Nullable<Bool>,
        military -> Nullable<Militarystatus>,
        elevation -> Nullable<Distance>,
        abandoned -> Nullable<Bool>,
        arp -> Geometry,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Airspacetype;
    use super::sql_types::Militarystatus;
    use super::sql_types::Altitude;
    use super::sql_types::Airspaceclass;

    airspace (id) {
        id -> Uuid,
        #[sql_name = "type"]
        type_ -> Airspacetype,
        #[max_length = 10]
        designator -> Nullable<Varchar>,
        name -> Nullable<Text>,
        military -> Nullable<Militarystatus>,
        upper_limit -> Nullable<Altitude>,
        lower_limit -> Nullable<Altitude>,
        maximum_limit -> Nullable<Altitude>,
        minimum_limit -> Nullable<Altitude>,
        conditional -> Nullable<Bool>,
        class -> Nullable<Airspaceclass>,
        area -> Geometry,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    fir (designator) {
        #[max_length = 4]
        designator -> Bpchar,
        #[max_length = 32]
        name -> Varchar,
        area -> Geometry,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Turndirection;
    use super::sql_types::Distance;
    use super::sql_types::Altitude;
    use super::sql_types::Speed;

    hold (id) {
        id -> Uuid,
        point -> Uuid,
        inbound_course -> Float4,
        turn_direction -> Turndirection,
        length_distance -> Nullable<Distance>,
        length_time -> Nullable<Float4>,
        upper_limit -> Nullable<Altitude>,
        lower_limit -> Nullable<Altitude>,
        speed_limit -> Nullable<Speed>,
        instruction -> Nullable<Text>,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    instrumentpoint (id) {
        id -> Uuid,
        #[max_length = 5]
        designator -> Varchar,
        designated -> Bool,
        aerodrome -> Nullable<Uuid>,
        threshold -> Nullable<Uuid>,
        navaid -> Nullable<Uuid>,
        location -> Geometry,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    metar (station) {
        #[max_length = 4]
        station -> Bpchar,
        raw -> Text,
        observed -> Nullable<Timestamp>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Navaidtype;
    use super::sql_types::Distance;

    navaid (id) {
        id -> Uuid,
        #[sql_name = "type"]
        type_ -> Navaidtype,
        #[max_length = 8]
        channel -> Nullable<Varchar>,
        angle -> Nullable<Float4>,
        distance -> Nullable<Distance>,
        location -> Geometry,
        #[max_length = 4]
        designator -> Nullable<Varchar>,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    navaidsystem (id) {
        id -> Uuid,
        #[max_length = 4]
        designator -> Varchar,
        name -> Nullable<Text>,
        source -> Nullable<Uuid>,
        location -> Nullable<Geometry>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    navaidsystemcomponent (system, navaid) {
        system -> Uuid,
        navaid -> Uuid,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    notam (issuer, number) {
        #[max_length = 4]
        issuer -> Bpchar,
        #[max_length = 8]
        number -> Bpchar,
        start_time -> Nullable<Timestamp>,
        end_time -> Nullable<Timestamp>,
        locations -> Text,
        centre -> Geometry,
        radius -> Int2,
        formatted -> Text,
        source -> Uuid,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    notamsource (id) {
        id -> Uuid,
        #[max_length = 4]
        location -> Nullable<Bpchar>,
        fetched -> Timestamp,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Distance;

    obstacle (id) {
        id -> Uuid,
        #[sql_name = "type"]
        #[max_length = 32]
        type_ -> Nullable<Varchar>,
        lighted -> Nullable<Bool>,
        multiple -> Nullable<Bool>,
        elevation -> Nullable<Distance>,
        source -> Nullable<Uuid>,
        #[max_length = 32]
        designator -> Nullable<Varchar>,
        location -> Geometry,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Altitude;

    preferredroute (id) {
        id -> Uuid,
        #[max_length = 5]
        start_point -> Varchar,
        #[max_length = 5]
        end_point -> Varchar,
        route -> Text,
        upper_limit -> Nullable<Altitude>,
        lower_limit -> Nullable<Altitude>,
        description -> Nullable<Text>,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Proceduretype;

    procedure (id) {
        id -> Uuid,
        #[max_length = 32]
        designator -> Varchar,
        #[sql_name = "type"]
        type_ -> Proceduretype,
        instruction -> Nullable<Text>,
        rnp -> Nullable<Float4>,
        aerodrome -> Nullable<Uuid>,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    procedurerunway (procedure, runway) {
        procedure -> Uuid,
        runway -> Uuid,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Transitiontype;

    proceduretransition (id) {
        id -> Uuid,
        procedure -> Uuid,
        #[max_length = 5]
        designator -> Nullable<Varchar>,
        #[sql_name = "type"]
        type_ -> Transitiontype,
        instruction -> Nullable<Text>,
        centreline -> Geometry,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Routetype;
    use super::sql_types::Militarystatus;

    route (id) {
        id -> Uuid,
        #[sql_name = "type"]
        type_ -> Routetype,
        #[max_length = 8]
        designator -> Varchar,
        military -> Nullable<Militarystatus>,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Altitude;

    routesegment (id) {
        id -> Uuid,
        route -> Uuid,
        upper_limit -> Nullable<Altitude>,
        lower_limit -> Nullable<Altitude>,
        rnp -> Nullable<Float4>,
        conditional -> Nullable<Bool>,
        start_point -> Uuid,
        end_point -> Uuid,
        report_start -> Nullable<Bool>,
        report_end -> Nullable<Bool>,
        unidirectional -> Nullable<Bool>,
        centreline -> Geometry,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Distance;

    runway (id) {
        id -> Uuid,
        aerodrome -> Nullable<Uuid>,
        #[max_length = 4]
        designator -> Varchar,
        bearing -> Nullable<Float4>,
        length -> Nullable<Distance>,
        width -> Nullable<Distance>,
        centreline -> Geometry,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Servicetype;

    service (id) {
        id -> Uuid,
        name -> Nullable<Text>,
        unit -> Nullable<Uuid>,
        callsign -> Nullable<Text>,
        #[sql_name = "type"]
        type_ -> Servicetype,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    serviceaerodrome (service, aerodrome) {
        service -> Uuid,
        aerodrome -> Uuid,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    serviceairspace (service, airspace) {
        service -> Uuid,
        airspace -> Uuid,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Radiochanneltype;

    serviceradiochannel (id) {
        id -> Uuid,
        service -> Uuid,
        #[sql_name = "type"]
        type_ -> Radiochanneltype,
        #[max_length = 8]
        channel -> Varchar,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    sigmet (fir, series) {
        #[max_length = 4]
        fir -> Bpchar,
        #[max_length = 4]
        series -> Varchar,
        raw -> Text,
        #[max_length = 16]
        hazard -> Varchar,
        geometry -> Geometry,
        valid_from -> Nullable<Timestamp>,
        valid_to -> Nullable<Timestamp>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    source (id) {
        id -> Uuid,
        #[sql_name = "source"]
        description -> Text,
        created -> Nullable<Timestamp>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;

    taf (station) {
        #[max_length = 4]
        station -> Bpchar,
        raw -> Text,
        issued -> Nullable<Timestamp>,
        valid_from -> Nullable<Timestamp>,
        valid_to -> Nullable<Timestamp>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Unittype;
    use super::sql_types::Militarystatus;

    unit (id) {
        id -> Uuid,
        name -> Nullable<Text>,
        #[max_length = 12]
        designator -> Nullable<Varchar>,
        #[sql_name = "type"]
        type_ -> Unittype,
        military -> Nullable<Militarystatus>,
        aerodrome -> Nullable<Uuid>,
        source -> Nullable<Uuid>,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use postgis_diesel::sql_types::Geometry;
    use super::sql_types::Visualpointtype;

    visualpoint (id) {
        id -> Uuid,
        name -> Text,
        description -> Nullable<Text>,
        #[sql_name = "type"]
        type_ -> Visualpointtype,
        location -> Geometry,
        source -> Nullable<Uuid>,
    }
}

diesel::joinable!(aerodrome -> source (source));
diesel::joinable!(airspace -> source (source));
diesel::joinable!(fir -> source (source));
diesel::joinable!(hold -> instrumentpoint (point));
diesel::joinable!(hold -> source (source));
diesel::joinable!(instrumentpoint -> aerodrome (aerodrome));
diesel::joinable!(instrumentpoint -> navaidsystem (navaid));
diesel::joinable!(instrumentpoint -> runway (threshold));
diesel::joinable!(instrumentpoint -> source (source));
diesel::joinable!(navaid -> source (source));
diesel::joinable!(navaidsystem -> source (source));
diesel::joinable!(navaidsystemcomponent -> navaid (navaid));
diesel::joinable!(navaidsystemcomponent -> navaidsystem (system));
diesel::joinable!(notam -> notamsource (source));
diesel::joinable!(obstacle -> source (source));
diesel::joinable!(preferredroute -> source (source));
diesel::joinable!(procedure -> aerodrome (aerodrome));
diesel::joinable!(procedure -> source (source));
diesel::joinable!(procedurerunway -> procedure (procedure));
diesel::joinable!(procedurerunway -> runway (runway));
diesel::joinable!(proceduretransition -> procedure (procedure));
diesel::joinable!(route -> source (source));
diesel::joinable!(routesegment -> route (route));
diesel::joinable!(runway -> aerodrome (aerodrome));
diesel::joinable!(runway -> source (source));
diesel::joinable!(service -> source (source));
diesel::joinable!(service -> unit (unit));
diesel::joinable!(serviceaerodrome -> aerodrome (aerodrome));
diesel::joinable!(serviceaerodrome -> service (service));
diesel::joinable!(serviceairspace -> airspace (airspace));
diesel::joinable!(serviceairspace -> service (service));
diesel::joinable!(serviceradiochannel -> service (service));
diesel::joinable!(unit -> aerodrome (aerodrome));
diesel::joinable!(unit -> source (source));
diesel::joinable!(visualpoint -> source (source));

diesel::allow_tables_to_appear_in_same_query!(
    aerodrome,
    airspace,
    fir,
    hold,
    instrumentpoint,
    metar,
    navaid,
    navaidsystem,
    navaidsystemcomponent,
    notam,
    notamsource,
    obstacle,
    preferredroute,
    procedure,
    procedurerunway,
    proceduretransition,
    route,
    routesegment,
    runway,
    service,
    serviceaerodrome,
    serviceairspace,
    serviceradiochannel,
    sigmet,
    source,
    taf,
    unit,
    visualpoint,
);
