#[derive(Debug, Clone)]
pub enum RollupQuery {
    ByTrackerRef { tracker_ref: String },
    ByWindow { since_utc: String, until_utc: String },
}
