## formatted atoms

distance-unit =
  { $unit ->
    [ft] ft
    [m] m
    [nm] nmi
    [sm] mi
    *[other] { other }
  }

distance = { $value } { distance-unit }

altitude = { distance }
  { $datum ->
    [sfc] agl
    [std] qne
    *[other] amsl
  }

speed-unit =
  { $unit ->
    [knot] kn
    [mach] mach
    *[other] { other }
  }

speed =
  { $unit ->
    [mach] M{ $value }
    *[other] { $value } { speed-unit }
  }

## search

search-placeholder = Search...

## features

feature-true = Yes
feature-false = No
feature-other = Other
feature-open = View

feature-bearing = { $value } °

feature-military-military = Military only
feature-military-joint = Joint civil-military

feature-aerodrome = Aerodrome
feature-aerodrome-icao = ICAO
feature-aerodrome-iata = IATA
feature-aerodrome-name = Name
feature-aerodrome-kind = Type
feature-aerodrome-kind-ad = Aerodrome
feature-aerodrome-kind-ah = Aerodrome/heliport
feature-aerodrome-kind-hp = Heliport
feature-aerodrome-kind-ls = Landing site
feature-aerodrome-private = Private use
feature-aerodrome-military = Military use
feature-aerodrome-elevation = Elevation
feature-aerodrome-abandoned = Abandoned
feature-aerodrome-arp = ARP

feature-aerodrome-meteo = Weather
feature-aerodrome-meteo-metar = METAR
feature-aerodrome-meteo-taf = TAF

feature-runways = Runways
feature-runways-designator = Designator
feature-runways-bearing = Bearing
feature-runways-length = Length
feature-runways-width = Width

feature-airspace = Airspace
feature-airspace-designator = Designator
feature-airspace-name = Name
feature-airspace-kind = Type
feature-airspace-kind-cta = CTA
feature-airspace-kind-oca = OCA
feature-airspace-kind-uta = UTA
feature-airspace-kind-tma = TMA
feature-airspace-kind-ctr = CTR
feature-airspace-kind-ota = OTA
feature-airspace-kind-sector = Sector
feature-airspace-kind-tsa = TSA
feature-airspace-kind-cba = CBA
feature-airspace-kind-rca = RCA
feature-airspace-kind-prohibited = Prohibited area
feature-airspace-kind-restricted = Restricted area
feature-airspace-kind-danger = Danger area
feature-airspace-kind-adiz = ADIZ
feature-airspace-kind-dangerous = Dangerous
feature-airspace-kind-asr = ASR
feature-airspace-kind-atz = ATZ
feature-airspace-kind-aiaa = AIAA
feature-airspace-kind-fbz = FBZ
feature-airspace-kind-fra = FRA
feature-airspace-kind-frz = FRZ
feature-airspace-kind-lfz = LFZ
feature-airspace-kind-npz = NPZ
feature-airspace-kind-osa = OSA
feature-airspace-kind-refuelling = Refuelling area
feature-airspace-kind-rmz = RMZ
feature-airspace-kind-rpz = RPZ
feature-airspace-kind-tmz = TMZ
feature-airspace-kind-tra = TRA
feature-airspace-kind-tra-g = TRA-G
feature-airspace-upper_limit = Upper limit
feature-airspace-lower_limit = Lower limit
feature-airspace-class = Class
feature-airspace-class-a = A
feature-airspace-class-b = B
feature-airspace-class-c = C
feature-airspace-class-d = D
feature-airspace-class-e = E
feature-airspace-class-f = F
feature-airspace-class-g = G

feature-fir = FIR
feature-fir-designator = Designator
feature-fir-name = Name

feature-hold = Hold
feature-holds = Holds
feature-hold-point = Holding fix
feature-hold-inbound_course = Inbound course
feature-hold-turn_direction = Turn direction
feature-hold-turn_direction-left = Left
feature-hold-turn_direction-right = Right
feature-hold-length_distance = Leg length
feature-hold-length_time = Leg length
feature-hold-length_time-value = { $value } mins
feature-hold-upper_limit = Upper limit
feature-hold-lower_limit = Lower limit
feature-hold-speed_limit = Speed limit
feature-hold-instruction = Instruction

feature-instrument-point = Fix
feature-instrument-point-designator = Designator
feature-instrument-point-designated = Named
feature-instrument-point-location = Location
feature-instrument-point-definition = Feature

feature-navaid = Navaid
feature-navaid-points = Colocated fixes
feature-navaid-designator = Designator
feature-navaid-name = Name
feature-navaid-location = Location
feature-navaid-component-dme = DME
feature-navaid-component-glidepath = Glidepath
feature-navaid-component-localiser = Localiser
feature-navaid-component-marker = Marker beacon
feature-navaid-component-ndb = NDB
feature-navaid-component-tacan = TACAN
feature-navaid-component-vor = VOR
feature-navaid-component-other = Navaid component
feature-navaid-component-designator = Designator
feature-navaid-component-channel = Channel
feature-navaid-component-angle = Declination
feature-navaid-component-distance = Offset
feature-navaid-component-location = Location

feature-obstacle = Obstacle
feature-obstacle-designator = Designator
feature-obstacle-type = Type
feature-obstacle-lighted = Lit
feature-obstacle-multiple = Group
feature-obstacle-elevation = Elevation
feature-obstacle-location = Location

feature-procedure = Procedure
feature-procedures = Procedures
feature-procedure-designator = Designator
feature-procedure-type = Type
feature-procedure-type-approach = Approach
feature-procedure-type-arrival = STAR
feature-procedure-type-departure = SID
feature-procedure-instruction = Instruction
feature-procedure-rnp = RNP
feature-procedure-aerodrome = Aerodrome

feature-route = Airway
feature-routes = Airways
feature-route-designator = Designator
feature-route-military = Military use
feature-route-report = Mandatory report

feature-sigmet = SIGMET
feature-sigmet-fir = Issuing FIR
feature-sigmet-series = Series
feature-sigmet-raw = SIGMET

feature-visual-point = VRP
feature-visual-point-type = Type
feature-visual-point-type-vrp = VRP
feature-visual-point-type-light = Beacon
feature-visual-point-description = Description
feature-visual-point-location = Location
feature-visual-point-name = Name

## toolbar

toolbar-tab-layers = "Layers"
toolbar-tab-sources = "Sources"
toolbar-tab-settings = "Settings"

toolbar-tab-zoom-in = "Zoom in"
toolbar-tab-zoom-out = "Zoom out"

## layers pane

pane-layers-title = Map layers

pane-layers-layer-surface-line = Surface lines (motorways, railways...)
pane-layers-layer-aerodrome = Aerodromes
pane-layers-layer-fir = Flight information regions
pane-layers-layer-airspace-cas = Controlled airspace
pane-layers-layer-airspace-segregated = Segregated airspace
pane-layers-layer-airspace-rpz = Drone restriction areas
pane-layers-layer-airspace-atz = Aerodrome traffic zones
pane-layers-layer-airspace-fra = Free-route airspace and NPZs
pane-layers-layer-airspace-mz = Transponder, radio mandatory zones
pane-layers-layer-fix = Fixes
pane-layers-layer-navaid = Navaids
pane-layers-layer-obstacle = Obstacles
pane-layers-layer-route = Airways
pane-layers-layer-sigmet = Active SIGMETs
pane-layers-layer-vrp = Visual reference points

pane-layers-hidden = Zoom in to see these features

## sources pane

pane-sources-title = Sources

pane-sources-state-pending = Pending
pane-sources-state-failure = Failed

pane-sources-upload = Upload new source
pane-sources-upload-importer = Importer
pane-sources-upload-importer-aixm = AIXM
pane-sources-upload-importer-nats-srd = NATS SRD
pane-sources-upload-importer-nats-vfr-db = NATS VFR database
pane-sources-upload-file = File
pane-sources-upload-submit = Upload

## settings pane

pane-settings-title = Settings

pane-settings-language = Language
pane-settings-language-en-GB = English (Great Britain)
pane-settings-language-fr-FR = Français (France)

pane-settings-theme = Theme
pane-settings-theme-light = Light
pane-settings-theme-dark = Dark

pane-settings-point-format = Coordinate format
pane-settings-point-format-dms = dd° mm′ ss.sss″
pane-settings-point-format-dms-short = ddmmss.sss
pane-settings-point-format-decimal = dd.ddd

## results pane

pane-results-title = Search results
pane-results-none = No results found
