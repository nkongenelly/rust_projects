use chrono::offset::Utc;
use chrono::{DateTime, NaiveDate};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
mod utils;
use utils::prompt_line;

/// Mutable state and configurations structure. Bundling these
/// together reduces the number of parameters passed to recursive functions.
struct ScanContext<'a> {
    map: &'a mut HashMap<String, usize>,
    rows: &'a mut HashMap<String, HashSet<u32>>,
    count_idat: &'a mut Option<bool>,
    samples_no: &'a u32,
    missing_map: &'a mut HashMap<String, Vec<String>>,
}

/// CLI entrypoint.
///
/// Usage: count_idat and fill in the below when prompted;
/// - <dir> [YYMMDD-YYMMDD]
/// - <dir>: path to the folder to scan recursively for idat files
/// - optional date range filters files by their filesystem created/modified date
fn main() {
    let path = loop {
        let input = prompt_line("Enter directory path: ");

        if input.is_empty() {
            println!("Path is required.");
            continue;
        }

        let dir = PathBuf::from(&input);

        if !dir.exists() {
            println!("Path does not exist.");
            continue;
        }

        break dir;
    };

    // parse optional date filter argument
    let filter_dates =
        prompt_line("Enter date filter (YYMMDD or YYMMDD-YYMMDD), or press Enter for no filter: ");
    let (start_date_opt, end_date_opt) = parse_filter_dates(filter_dates.as_str());
    // Use to_string_lossy to avoid panics on non-UTF-8 paths.
    let path_string = path.as_os_str().to_string_lossy().into_owned();
    let samples_no = prompt_samples_per_chip(&path_string).unwrap_or(0);

    // read directory
    let mut map: HashMap<String, usize> = HashMap::new();
    // set of row numbers (as u32) seen for that sample
    let mut rows: HashMap<String, HashSet<u32>> = HashMap::new();
    let mut missing_map: HashMap<String, Vec<String>> = HashMap::new();
    let mut count_idat: Option<bool> = None;
    // Bundle mutable state into a context to avoid large argument lists.
    let mut ctx = ScanContext {
        map: &mut map,
        rows: &mut rows,
        count_idat: &mut count_idat,
        samples_no: &samples_no,
        missing_map: &mut missing_map,
    };

    if let Err(e) = read_directory(&path, start_date_opt, end_date_opt, &mut ctx) {
        eprintln!("Error reading directory {}: {}", path.display(), e);
    }

    // Print missing samples per sample_id if idat files were found (or no date filter excluded them).
    if count_idat != Some(false) {
        for (sample_id, missing) in &missing_map {
            if !&missing.is_empty() {
                println!("Chip '{sample_id}' missing the following samples:\n{missing:?}\n",);
            }
        }
    }

    if map.is_empty() {
        println!(
            "The idat files in given directory {:?} do not match the date filter {:?}-{:?}",
            &path, start_date_opt, end_date_opt,
        );
    } else {
        for (_ext, count) in map {
            println!(
                "Total chip samples found in '{path}' matchig given date filters are; \t{count}.\n\n",
                path = path.display(),
            );
        }
    }
}

fn parse_filter_dates(s: &str) -> (Option<NaiveDate>, Option<NaiveDate>) {
    if s.trim().is_empty() {
        println!("No date filters passed. All folders in directory will be checked.",);
        return (None, None);
    }
    let mut iter = s.split('-');
    let start_token = iter.next().unwrap_or("");
    let end_token = iter.next().unwrap_or("");

    let start = if start_token.is_empty() {
        None
    } else {
        match NaiveDate::parse_from_str(start_token, "%y%m%d") {
            Ok(d) => Some(d),
            Err(e) => {
                eprintln!(
                    "Warning: failed to parse start date '{start_token}' as YYMMDD. Error:  {e}",
                );
                None
            }
        }
    };

    let end = if end_token.is_empty() {
        None
    } else {
        match NaiveDate::parse_from_str(end_token, "%y%m%d") {
            Ok(d) => Some(d),
            Err(e) => {
                eprintln!("Warning: failed to parse end date '{end_token}' as YYMMDD. Error: {e}",);
                None
            }
        }
    };

    (start, end)
}

/// Build the ordered list of expected sample position tokens (e.g. R01C01)
/// for a chip that has `samples_no` samples. This is used to compare which
/// positions were not seen while scanning idat files.
fn build_expected_samples(samples_no: u32) -> Vec<String> {
    let mut expected: Vec<String> = Vec::new();
    let mut row_count = 1i32;
    // columns commonly go 1..=8; rows per column are produced until samples_no
    for col in 1..=8 {
        let max_row = samples_no as i32;
        for row in 1..=12 {
            if row_count > max_row {
                break;
            }
            row_count += 1;
            expected.push(format!("R{row:02}C{col:02}"));
        }
    }
    expected
}

/// Parse an idat filename and return (sample_id, row_col_token) when the
/// filename matches the expected patterns (e.g. "SAMPLE_R03C02_Red.idat").
/// Returns None for non-idat or unparsable names.
fn parse_idat_filename(file_name: &str) -> Option<(String, String)> {
    // look for _Red. or _Grn. and split there to isolate sample part
    let (sample_part, _) = if let Some((l, r)) = file_name.split_once("_Red.") {
        (l, r)
    } else if let Some((l, r)) = file_name.split_once("_Grn.") {
        (l, r)
    } else {
        return None;
    };

    // sample_part is like "SAMPLE_..._R03C02" - we want the last two underscore
    // separated fields: sample id and the RxxCyy token.
    let mut rev_iter = sample_part.rsplit('_');
    let row_col = rev_iter.next().unwrap_or("").to_string();
    let sample_id = rev_iter.next().unwrap_or("").to_string();

    // validate row_col token contains R and C
    if row_col.contains('R') && row_col.contains('C') {
        Some((sample_id, row_col))
    } else {
        None
    }
}

/// Get a file's creation time or fallback to modified time as a NaiveDate.
fn file_created_date(metadata: &fs::Metadata) -> Option<NaiveDate> {
    let sec = metadata.created().or_else(|_| metadata.modified());
    match sec {
        Ok(s) => {
            let dt: DateTime<Utc> = s.into();
            Some(dt.date_naive())
        }
        Err(_) => None,
    }
}

fn prompt_samples_per_chip(dir_str: &str) -> Option<u32> {
    let mut expected_sample_dict = HashMap::new();
    expected_sample_dict.insert("EPICv2", 8);
    expected_sample_dict.insert("H3Africa", 8);
    expected_sample_dict.insert("GSA+MDv3", 24);
    expected_sample_dict.insert("Pulses", 24);

    let mut prompt_msg = "Enter expected number of samples per chip: ".to_string();
    let mut expected_sample_no: Option<u32> = None;
    for (array, &sample_no) in &expected_sample_dict {
        if dir_str.contains(array) {
            expected_sample_no = Some(sample_no);
            prompt_msg = format!(
                "Array {array} detected. Number of samples expected is {sample_no}.\n\
                    Press Enter to contiune or enter another expected number of samples:",
            );
            break;
        }
    }
    loop {
        let input = prompt_line(&prompt_msg);
        if input.is_empty() {
            // accept the default if present
            if let Some(d) = expected_sample_no {
                println!("Using default: {d} samples per chip",);
                println!(
                    "Expect {} samples ({} total idat files) per chip.\n",
                    d,
                    d * 2,
                );
                return Some(d);
            } else {
                println!("No default available - please enter a number.");
                continue;
            }
        }

        match input.parse::<u32>() {
            Ok(n) => {
                println!(
                    "Expect {} samples ({} total idat files) per chip.\n",
                    n,
                    n * 2,
                );
                return Some(n);
            }
            Err(_) => {
                println!("Please enter a valid positive integer (e.g. 4).");
                continue;
            }
        }
    }
}

fn read_directory(
    path: &Path,
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
    ctx: &mut ScanContext,
) -> Result<(), Box<dyn std::error::Error>> {
    let dir_iter = fs::read_dir(path)?;
    // check if directory appears empty
    let mut dir_stat = fs::read_dir(path)?;
    let is_empty = dir_stat.next().is_none();
    let mut found_idat: Option<bool> = None;
    let mut no_idat_paths: Vec<String> = Vec::new();

    // Build expected sample positions once for this chip
    let mut expected_samples_list = build_expected_samples(*ctx.samples_no);

    for entry_res in dir_iter {
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => continue,
        };

        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        if metadata.is_dir() {
            if let Some(dir_name) = entry.file_name().to_str()
                && !dir_name.starts_with('.')
            {
                // recursive call uses path directly with same context
                let _ = read_directory(&entry.path(), start_date, end_date, ctx);
            }
            continue;
        }

        // file handling: prefer created, fallback to modified
        let created_date = match file_created_date(&metadata) {
            Some(d) => d,
            None => continue,
        };

        // decide whether this file falls within date filters
        let should_count = if start_date.is_none() && end_date.is_none() {
            *ctx.count_idat = None;
            true
        } else {
            let start_ok = start_date.is_none_or(|s| s <= created_date);
            let end_ok = end_date.is_none_or(|e| created_date <= e);
            let matched = start_ok && end_ok;
            *ctx.count_idat = Some(matched);
            matched
        };

        if should_count {
            let file_name = match entry.file_name().to_str() {
                Some(n) => n.to_string(),
                None => continue,
            };

            if let Some((sample_id, row_col_no)) = parse_idat_filename(&file_name) {
                found_idat = Some(true);

                // track seen rows for the parsed sample id
                if let Some(row_no_str) = row_col_no
                    .split_once('C')
                    .and_then(|(a, _)| a.split_once('R').map(|(_, r)| r))
                    && let Ok(row_no) = row_no_str.parse::<u32>()
                {
                    ctx.rows
                        .entry(sample_id.clone())
                        .or_default()
                        .insert(row_no);
                }

                if let Some(pos) = expected_samples_list.iter().position(|x| *x == row_col_no) {
                    // remove seen position and record missing for the sample
                    expected_samples_list.remove(pos);
                    ctx.missing_map.insert(
                        format!(
                            "{sample} in {path}",
                            sample = sample_id,
                            path = path.display()
                        ),
                        expected_samples_list.clone(),
                    );
                    let count = ctx.map.get("idat").copied().unwrap_or(0) + 1;
                    ctx.map.insert("idat".to_string(), count);
                }
            } else if found_idat.is_none() {
                found_idat = Some(false);
            }
        } else if found_idat.is_none() {
            found_idat = Some(false);
        }
    }

    if (found_idat == Some(false) && !no_idat_paths.contains(&path.display().to_string()))
        || is_empty
    {
        no_idat_paths.push(path.display().to_string());
        let start_date_str = &start_date
            .map(|d| d.format("%y%m%d").to_string()) // Format if Some
            .unwrap_or_else(|| "No date".to_string());
        let end_date_str = &end_date
            .map(|d| d.format("%y%m%d").to_string()) // Format if Some
            .unwrap_or_else(|| "No date".to_string());
        println!(
            "No idat file found in given directory {:?} within date filter {:?}-{:?}",
            &path, start_date_str, end_date_str
        );
    }

    Ok(())
}
