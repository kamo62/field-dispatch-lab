use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
struct Technician {
    id: String,
    available: u32,
}

#[derive(Clone, Debug)]
struct Booking {
    technician: String,
    start: u32,
    end: u32,
}

#[derive(Clone, Debug)]
struct Absence {
    technician: String,
    start: u32,
    end: u32,
}

#[derive(Clone, Debug)]
struct Job {
    id: String,
    site: String,
    window_start: u32,
    window_end: u32,
    duration: u32,
    spare: Option<String>,
}

#[derive(Debug)]
struct Scenario {
    technicians: Vec<Technician>,
    bookings: Vec<Booking>,
    absences: Vec<Absence>,
    jobs: Vec<Job>,
    spares: BTreeMap<String, u32>,
    travel: BTreeMap<(String, String), u32>,
}

#[derive(Debug, PartialEq, Eq)]
struct Assignment {
    job: String,
    technician: String,
    start: u32,
    end: u32,
    spare: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    assignments: Vec<Assignment>,
    unscheduled: Vec<String>,
    spares_used: BTreeMap<String, u32>,
}

fn parse_time(value: &str) -> Result<u32, String> {
    let (hours, minutes) = value
        .split_once(':')
        .ok_or_else(|| format!("invalid time {value}"))?;
    let hours = hours
        .parse::<u32>()
        .map_err(|_| format!("invalid time {value}"))?;
    let minutes = minutes
        .parse::<u32>()
        .map_err(|_| format!("invalid time {value}"))?;
    if hours > 23 || minutes > 59 {
        return Err(format!("invalid time {value}"));
    }
    Ok(hours * 60 + minutes)
}

fn format_time(value: u32) -> String {
    format!("{:02}:{:02}", value / 60, value % 60)
}

fn parse_case(input: &str) -> Result<Scenario, String> {
    let mut scenario = Scenario {
        technicians: Vec::new(),
        bookings: Vec::new(),
        absences: Vec::new(),
        jobs: Vec::new(),
        spares: BTreeMap::new(),
        travel: BTreeMap::new(),
    };
    for (line_no, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        let invalid = || format!("line {}: invalid record", line_no + 1);
        match fields.as_slice() {
            ["technician", id, available] => scenario.technicians.push(Technician {
                id: (*id).to_string(),
                available: parse_time(available)?,
            }),
            ["booking", technician, _id, start, end] => scenario.bookings.push(Booking {
                technician: (*technician).to_string(),
                start: parse_time(start)?,
                end: parse_time(end)?,
            }),
            ["absence", technician, start, end] => scenario.absences.push(Absence {
                technician: (*technician).to_string(),
                start: parse_time(start)?,
                end: parse_time(end)?,
            }),
            ["spare", part, quantity] => {
                scenario.spares.insert(
                    (*part).to_string(),
                    quantity.parse::<u32>().map_err(|_| invalid())?,
                );
            }
            ["job", id, site, window_start, window_end, duration, spare] => {
                scenario.jobs.push(Job {
                    id: (*id).to_string(),
                    site: (*site).to_string(),
                    window_start: parse_time(window_start)?,
                    window_end: parse_time(window_end)?,
                    duration: duration.parse::<u32>().map_err(|_| invalid())?,
                    spare: if *spare == "-" {
                        None
                    } else {
                        Some((*spare).to_string())
                    },
                })
            }
            ["travel", technician, job, minutes] => {
                scenario.travel.insert(
                    ((*technician).to_string(), (*job).to_string()),
                    minutes.parse::<u32>().map_err(|_| invalid())?,
                );
            }
            _ => return Err(invalid()),
        }
    }
    if scenario.technicians.is_empty() || scenario.jobs.is_empty() {
        return Err("case requires technicians and jobs".to_string());
    }
    Ok(scenario)
}

fn candidate_start(
    scenario: &Scenario,
    technician: &Technician,
    job: &Job,
    available: u32,
) -> Option<u32> {
    let travel = *scenario
        .travel
        .get(&(technician.id.clone(), job.site.clone()))?;
    let mut start = job.window_start.max(available + travel);
    for _ in 0..(scenario.absences.len() + scenario.bookings.len() + 2) {
        let mut changed = false;
        for absence in scenario
            .absences
            .iter()
            .filter(|row| row.technician == technician.id)
        {
            if start < absence.end && start + job.duration > absence.start {
                start = job.window_start.max(absence.end + travel);
                changed = true;
            }
        }
        for booking in scenario
            .bookings
            .iter()
            .filter(|row| row.technician == technician.id)
        {
            if start < booking.end && start + job.duration > booking.start {
                start = job.window_start.max(booking.end + travel);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    if start + job.duration <= job.window_end {
        Some(start)
    } else {
        None
    }
}

fn evaluate(scenario: &Scenario) -> Result<Outcome, String> {
    let mut available: BTreeMap<String, u32> = scenario
        .technicians
        .iter()
        .map(|technician| (technician.id.clone(), technician.available))
        .collect();
    for booking in &scenario.bookings {
        if booking.end < booking.start {
            return Err(format!(
                "booking for {} ends before it starts",
                booking.technician
            ));
        }
        let current = available.entry(booking.technician.clone()).or_default();
        *current = (*current).max(booking.end);
    }
    let mut remaining_spares = scenario.spares.clone();
    let mut spares_used = BTreeMap::new();
    let mut assignments = Vec::new();
    let mut unscheduled = Vec::new();

    for job in &scenario.jobs {
        if let Some(part) = &job.spare {
            if remaining_spares.get(part).copied().unwrap_or(0) == 0 {
                unscheduled.push(format!("{} (no {part})", job.id));
                continue;
            }
        }
        let mut candidates = Vec::new();
        for technician in &scenario.technicians {
            let ready = available
                .get(&technician.id)
                .copied()
                .unwrap_or(technician.available);
            if let Some(start) = candidate_start(scenario, technician, job, ready) {
                candidates.push((start, technician.id.clone()));
            }
        }
        candidates.sort();
        if let Some((start, technician_id)) = candidates.into_iter().next() {
            let end = start + job.duration;
            available.insert(technician_id.clone(), end);
            if let Some(part) = &job.spare {
                *remaining_spares.get_mut(part).expect("checked spare") -= 1;
                *spares_used.entry(part.clone()).or_default() += 1;
            }
            assignments.push(Assignment {
                job: job.id.clone(),
                technician: technician_id,
                start,
                end,
                spare: job.spare.clone(),
            });
        } else {
            unscheduled.push(format!("{} (no feasible window)", job.id));
        }
    }
    Ok(Outcome {
        assignments,
        unscheduled,
        spares_used,
    })
}

fn render(outcome: &Outcome) -> String {
    let mut result = String::from("Dispatch:\n");
    for assignment in &outcome.assignments {
        let suffix = assignment
            .spare
            .as_ref()
            .map(|part| format!(" spare={part}"))
            .unwrap_or_default();
        result.push_str(&format!(
            "  {} {} {}-{}{}\n",
            assignment.job,
            assignment.technician,
            format_time(assignment.start),
            format_time(assignment.end),
            suffix
        ));
    }
    for unscheduled in &outcome.unscheduled {
        result.push_str(&format!("  UNSCHEDULED {unscheduled}\n"));
    }
    result.push_str("Spares used:\n");
    for (part, quantity) in &outcome.spares_used {
        result.push_str(&format!("  {part} {quantity}\n"));
    }
    result
}

fn run(path: &Path) -> Result<String, String> {
    let input = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let scenario = parse_case(&input)?;
    Ok(render(&evaluate(&scenario)?))
}

fn main() {
    let fixture = env::args()
        .nth(1)
        .unwrap_or_else(|| "fixtures/case.tsv".to_string());
    match run(Path::new(&fixture)) {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("field-dispatch-lab: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/case.tsv");
        fs::read_to_string(path).expect("checked-in case fixture")
    }

    #[test]
    fn schedules_six_jobs_with_existing_bookings_absence_and_one_spare() {
        let scenario = parse_case(&fixture()).unwrap();
        let outcome = evaluate(&scenario).unwrap();
        assert_eq!(outcome.assignments.len(), 6);
        assert!(outcome.unscheduled.is_empty());
        assert_eq!(outcome.spares_used.get("SEAL-KIT"), Some(&1));
        assert_eq!(
            outcome
                .assignments
                .iter()
                .find(|row| row.job == "WO-106")
                .unwrap()
                .technician,
            "T-BEN"
        );
        assert!(
            outcome
                .assignments
                .iter()
                .find(|row| row.job == "WO-106")
                .unwrap()
                .start
                >= parse_time("11:00").unwrap()
        );
        assert!(outcome
            .assignments
            .iter()
            .filter(|row| row.technician == "T-ADA")
            .all(|row| row.start >= parse_time("09:30").unwrap()));
        assert!(outcome
            .assignments
            .iter()
            .filter(|row| row.technician == "T-CAI")
            .all(|row| row.start >= parse_time("09:30").unwrap()));
    }

    #[test]
    fn cli_output_matches_checked_in_expected_output() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"));
        let actual = run(&base.join("fixtures/case.tsv")).unwrap();
        let expected = fs::read_to_string(base.join("fixtures/expected.txt")).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn spare_is_not_double_allocated() {
        let input = fixture().replace(
            "job WO-104 SITE-4 09:00 13:00 30 -",
            "job WO-104 SITE-4 09:00 13:00 30 SEAL-KIT",
        );
        let scenario = parse_case(&input).unwrap();
        let outcome = evaluate(&scenario).unwrap();
        assert!(outcome
            .unscheduled
            .iter()
            .any(|row| row.starts_with("WO-104 (no SEAL-KIT)")));
    }
}
