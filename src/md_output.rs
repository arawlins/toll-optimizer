use crate::trip_analyzer::{
    DayType, Direction, PricingResponse, TransponderSummaryByDistance, TransponderSummaryByTime,
};
use std::collections::HashMap;
use std::io::Write;

/// Input data for a complete Markdown analysis report.
pub struct AnalysisMarkdownReport<'report, 'trips> {
    /// Time-based clustering summaries to render.
    pub summaries_by_time: &'report [TransponderSummaryByTime<'trips>],
    /// Distance-based clustering summaries to render.
    pub summaries_by_distance: &'report [TransponderSummaryByDistance<'trips>],
    /// Number of statement rows accepted as trips.
    pub total_processed: usize,
    /// Number of statement rows skipped.
    pub total_skipped: usize,
    /// Total recorded bill cost in dollars.
    pub total_cost: f64,
    /// Optional list of `(year, total_cost)` bill comparisons across other embedded rate years.
    pub yearly_cost_comparisons: &'report [(u32, f64)],
    /// Total potential savings from time-based optimization.
    pub total_time_savings: f64,
    /// Total potential savings from distance-based optimization.
    pub total_distance_savings: f64,
    /// Unknown access points encountered while parsing.
    pub unknown_points: &'report [String],
    /// Unknown vehicle classes encountered while parsing.
    pub unknown_vehicle_classes: &'report [String],
    /// Camera charges grouped by transponder or plate.
    pub camera_charges: &'report HashMap<String, f64>,
    /// Whether to show individual trip details.
    pub show_summary: bool,
}

/// Prints a comprehensive analysis report in Markdown format.
///
/// This function generates a structured report containing both time-based and
/// distance-based clustering results. It uses tables to display metrics and
/// lists detailed trip data for each cluster.
///
/// # Arguments
///
/// * `report` - Complete analysis report data to render.
///
/// # Example
///
/// ```rust,no_run
/// // Assuming summaries are already generated
/// # let time_summaries = vec![];
/// # let dist_summaries = vec![];
/// # let camera_charges = std::collections::HashMap::new();
/// let report = toll_optimizer::AnalysisMarkdownReport {
///     summaries_by_time: &time_summaries,
///     summaries_by_distance: &dist_summaries,
///     total_processed: 10,
///     total_skipped: 2,
///     total_cost: 100.0,
///     yearly_cost_comparisons: &[],
///     total_time_savings: 5.0,
///     total_distance_savings: 2.0,
///     unknown_points: &[],
///     unknown_vehicle_classes: &[],
///     camera_charges: &camera_charges,
///     show_summary: false,
/// };
/// toll_optimizer::print_markdown(report);
/// ```
/// Writes a comprehensive analysis report in Markdown format to the provided writer.
pub fn write_markdown<W: Write>(
    mut writer: W,
    report: AnalysisMarkdownReport<'_, '_>,
) -> std::io::Result<()> {
    let AnalysisMarkdownReport {
        summaries_by_time,
        summaries_by_distance,
        total_processed,
        total_skipped,
        total_cost,
        yearly_cost_comparisons,
        total_time_savings,
        total_distance_savings,
        unknown_points,
        unknown_vehicle_classes,
        camera_charges,
        show_summary,
    } = report;

    writeln!(writer, "# Toll Optimizer Analysis Report\n")?;

    writeln!(writer, "## Processing Summary\n")?;
    writeln!(writer, "| Metric | Value |")?;
    writeln!(writer, "| --- | --- |")?;
    writeln!(writer, "| Trips Processed | {} |", total_processed)?;
    writeln!(writer, "| Trips Skipped | {} |", total_skipped)?;
    writeln!(writer, "| Total Bill Cost | ${:.2} |", total_cost)?;
    for &(year, cost) in yearly_cost_comparisons {
        writeln!(
            writer,
            "| Total Bill Cost ({} Rates) | ${:.2} |",
            year, cost
        )?;
    }
    writeln!(
        writer,
        "| Potential Time-Based Savings | ${:.2} |",
        total_time_savings
    )?;
    writeln!(
        writer,
        "| Potential Distance-Based Savings | ${:.2} |",
        total_distance_savings
    )?;
    writeln!(writer)?;

    if !unknown_points.is_empty() {
        writeln!(writer, "### Unrecognized Access Points\n")?;
        for point in unknown_points {
            writeln!(writer, "- {} | NOT RECOGNIZED", point)?;
        }
        writeln!(writer)?;
    }

    if !unknown_vehicle_classes.is_empty() {
        writeln!(writer, "### Unrecognized Vehicle Classes\n")?;
        for class in unknown_vehicle_classes {
            writeln!(writer, "- {} | NOT RECOGNIZED", class)?;
        }
        writeln!(writer)?;
    }

    if !camera_charges.is_empty() {
        writeln!(writer, "### Camera Charges\n")?;
        writeln!(writer, "| Transponder/Plate | Charge |")?;
        writeln!(writer, "| --- | --- |")?;
        let mut plates: Vec<_> = camera_charges.keys().collect();
        plates.sort();
        let mut show_recommendation = false;
        for plate in plates {
            let charge = camera_charges[plate];
            writeln!(writer, "| {} | ${:.2} |", plate, charge)?;
            if charge > 31.50 {
                show_recommendation = true;
            }
        }
        writeln!(writer)?;
        if show_recommendation {
            writeln!(
                writer,
                "> **Tip:** Leasing a transponder for $31.50 (plus applicable taxes) per year will save you money on the camera charges.\n"
            )?;
        }
    }

    writeln!(writer, "## Time-Based Analysis\n")?;
    for summary in summaries_by_time {
        writeln!(
            writer,
            "### Transponder: {}, Direction: {:?}\n",
            summary.transponder_plate, summary.direction
        )?;

        for centroid in &summary.centroids {
            writeln!(writer, "#### Trips near {}\n", centroid.centroid_time)?;
            writeln!(writer, "| Metric | Value |")?;
            writeln!(writer, "| --- | --- |")?;
            writeln!(
                writer,
                "| Average Entry Time | {} |",
                centroid.average_entry_time
            )?;
            writeln!(
                writer,
                "| Total Distance | {:.3} km |",
                centroid.total_distance
            )?;
            writeln!(
                writer,
                "| Total Toll Charge | ${:.2} |",
                centroid.total_toll_charge
            )?;

            if centroid.total_toll_charge_previous_timeslot < centroid.total_toll_charge - 0.005 {
                let savings =
                    centroid.total_toll_charge - centroid.total_toll_charge_previous_timeslot;
                writeln!(
                    writer,
                    "| Toll (Prev Timeslot) | ${:.2} (Save ${:.2}) |",
                    centroid.total_toll_charge_previous_timeslot, savings
                )?;
            }
            if centroid.total_toll_charge_next_timeslot < centroid.total_toll_charge - 0.005 {
                let savings = centroid.total_toll_charge - centroid.total_toll_charge_next_timeslot;
                writeln!(
                    writer,
                    "| Toll (Next Timeslot) | ${:.2} (Save ${:.2}) |",
                    centroid.total_toll_charge_next_timeslot, savings
                )?;
            }
            if centroid.total_optimized_savings > 0.0 {
                writeln!(
                    writer,
                    "| Potential Savings | ${:.2} |",
                    centroid.total_optimized_savings
                )?;
            }
            writeln!(writer)?;

            if !show_summary && !centroid.trips.is_empty() {
                writeln!(
                    writer,
                    "| Date | Time | Route | Distance | Type | Cost | Optimization |"
                )?;
                writeln!(writer, "| --- | --- | --- | --- | --- | --- | --- |")?;
                for trip_summary in &centroid.trips {
                    let trip = trip_summary.trip;
                    let day_type_str = match trip.day_type {
                        Some(DayType::Holiday) => "Holiday",
                        Some(DayType::Weekend) => "Weekend",
                        Some(DayType::Weekday) => "Weekday",
                        None => "Unknown",
                    };

                    let mut opt_msgs = Vec::new();
                    let current_cost = trip.get_total_recorded_cost();
                    if let Some(prev) = trip_summary.total_cost_previous_timeslot
                        && prev < current_cost - 0.005
                    {
                        opt_msgs.push(format!("Prev: ${:.2}", prev));
                    }
                    if let Some(next) = trip_summary.total_cost_next_timeslot
                        && next < current_cost - 0.005
                    {
                        opt_msgs.push(format!("Next: ${:.2}", next));
                    }

                    writeln!(
                        writer,
                        "| {} | {} | {} -> {} | {}km | {} | ${:.2} | {} |",
                        trip.date_of_trip,
                        trip.entry_time,
                        trip.entry_point,
                        trip.exit_point,
                        trip.distance_km,
                        day_type_str,
                        current_cost,
                        opt_msgs.join(", ")
                    )?;
                }
                writeln!(writer)?;
            }
        }
    }

    writeln!(writer, "## Distance-Based Analysis\n")?;
    for summary in summaries_by_distance {
        writeln!(
            writer,
            "### Transponder: {}, Direction: {:?}\n",
            summary.transponder_plate, summary.direction
        )?;

        for centroid in &summary.centroids {
            let entry = centroid
                .representative_entry
                .as_deref()
                .unwrap_or("Unknown");
            let exit = centroid.representative_exit.as_deref().unwrap_or("Unknown");
            writeln!(
                writer,
                "#### {} -> {} (Avg: {:.2} km)\n",
                entry, exit, centroid.average_distance
            )?;

            writeln!(writer, "| Metric | Value |")?;
            writeln!(writer, "| --- | --- |")?;
            writeln!(
                writer,
                "| Total Toll Charge | ${:.2} |",
                centroid.total_toll_charge
            )?;
            if centroid.total_optimized_savings > 0.0 {
                writeln!(
                    writer,
                    "| Potential Savings | ${:.2} |",
                    centroid.total_optimized_savings
                )?;
            }
            writeln!(writer)?;

            if !show_summary && !centroid.trips.is_empty() {
                writeln!(
                    writer,
                    "| Date | Time | Route | Distance | Type | Cost | Note |"
                )?;
                writeln!(writer, "| --- | --- | --- | --- | --- | --- | --- |")?;
                for trip_summary in &centroid.trips {
                    let trip = trip_summary.trip;
                    let day_type_str = match trip.day_type {
                        Some(DayType::Holiday) => "Holiday",
                        Some(DayType::Weekend) => "Weekend",
                        Some(DayType::Weekday) => "Weekday",
                        None => "Unknown",
                    };
                    let note = trip_summary.optimization_note.as_deref().unwrap_or("");
                    writeln!(
                        writer,
                        "| {} | {} | {} -> {} | {}km | {} | ${:.2} | {} |",
                        trip.date_of_trip,
                        trip.entry_time,
                        trip.entry_point,
                        trip.exit_point,
                        trip.distance_km,
                        day_type_str,
                        trip.get_total_recorded_cost(),
                        note
                    )?;
                }
                writeln!(writer)?;
            }
        }
    }

    Ok(())
}

/// Prints a comprehensive analysis report in Markdown format to standard output.
pub fn print_markdown(report: AnalysisMarkdownReport<'_, '_>) {
    let stdout = std::io::stdout();
    let mut handle = std::io::BufWriter::new(stdout.lock());
    let _ = write_markdown(&mut handle, report);
}

/// Writes a live pricing report in Markdown format to the provided writer.
pub fn write_pricing_markdown<W: Write>(
    mut writer: W,
    pricing: &PricingResponse,
    date: &str,
    time: &str,
) -> std::io::Result<()> {
    writeln!(writer, "# Toll Optimizer Live Pricing Report\n")?;
    writeln!(writer, "**Date:** {}  ", date)?;
    writeln!(writer, "**Time:** {}  ", time)?;
    writeln!(writer, "**Day Type:** {}\n", pricing.day_type)?;

    writeln!(writer, "## Timeslot Comparison\n")?;
    writeln!(writer, "| Timeslot | Average EB | Average WB |")?;
    writeln!(writer, "| --- | --- | --- |")?;
    writeln!(
        writer,
        "| **Current:** {} | {:.2}¢/km | {:.2}¢/km |",
        pricing.current.timeslot, pricing.current.average_eb, pricing.current.average_wb
    )?;
    writeln!(
        writer,
        "| **Next:** {} | {:.2}¢/km | {:.2}¢/km |",
        pricing.next.timeslot, pricing.next.average_eb, pricing.next.average_wb
    )?;
    writeln!(writer)?;

    let current_avg = (pricing.current.average_eb + pricing.current.average_wb) / 2.0;
    let next_avg = (pricing.next.average_eb + pricing.next.average_wb) / 2.0;

    writeln!(writer, "## Optimization Strategy\n")?;
    if next_avg < current_avg - 0.001 {
        writeln!(
            writer,
            "> **Tip:** Waiting for the next timeslot ({}) could save you money!  ",
            pricing.next.timeslot
        )?;
        writeln!(
            writer,
            "> Average rates are expected to drop by approximately {:.2}¢/km.",
            current_avg - next_avg
        )?;
    } else if next_avg > current_avg + 0.001 {
        writeln!(
            writer,
            "> **Tip:** Leave now ({}) to avoid higher rates in the next timeslot!  ",
            pricing.current.timeslot
        )?;
        writeln!(
            writer,
            "> Average rates are expected to increase by approximately {:.2}¢/km.",
            next_avg - current_avg
        )?;
    } else {
        writeln!(
            writer,
            "> Rates are expected to remain stable in the next timeslot."
        )?;
    }
    writeln!(writer)?;

    Ok(())
}

/// Prints a live pricing report in Markdown format to standard output.
pub fn print_pricing_markdown(pricing: &PricingResponse, date: &str, time: &str) {
    let stdout = std::io::stdout();
    let mut handle = std::io::BufWriter::new(stdout.lock());
    let _ = write_pricing_markdown(&mut handle, pricing, date, time);
}

/// Input data for a single-trip Markdown cost report.
pub struct SingleTripMarkdownReport<'a> {
    /// Entry access point.
    pub entry: &'a str,
    /// Exit access point.
    pub exit: &'a str,
    /// Trip date displayed in the report.
    pub date: &'a str,
    /// Trip time displayed in the report.
    pub time: &'a str,
    /// Vehicle class label.
    pub class: &'a str,
    /// Calculated route distance in kilometers.
    pub distance_km: f64,
    /// Calculated travel direction.
    pub direction: &'a Direction,
    /// Calculated pricing day type.
    pub day_type: &'a DayType,
    /// Base route toll in dollars, excluding fixed trip charge.
    pub cost: f64,
}

/// Writes a single trip cost report in Markdown format to the provided writer.
pub fn write_single_trip_markdown<W: Write>(
    mut writer: W,
    report: SingleTripMarkdownReport<'_>,
) -> std::io::Result<()> {
    writeln!(writer, "# Toll Optimizer Single Trip Report\n")?;
    writeln!(writer, "| Metric | Value |")?;
    writeln!(writer, "| --- | --- |")?;
    writeln!(
        writer,
        "| **Route** | {} -> {} |",
        report.entry, report.exit
    )?;
    writeln!(writer, "| **Date** | {} |", report.date)?;
    writeln!(writer, "| **Time** | {} |", report.time)?;
    writeln!(writer, "| **Vehicle Class** | {} |", report.class)?;
    writeln!(writer, "| **Distance** | {:.3} km |", report.distance_km)?;
    writeln!(writer, "| **Direction** | {:?} |", report.direction)?;
    writeln!(writer, "| **Day Type** | {:?} |", report.day_type)?;
    writeln!(writer, "| **Base Toll** | ${:.2} |", report.cost)?;
    writeln!(writer, "| **Trip Charge** | $1.00 |")?;
    writeln!(
        writer,
        "| **Total Estimated Cost** | **${:.2}** |",
        report.cost + 1.00
    )?;
    writeln!(writer)?;

    Ok(())
}

/// Prints a single trip cost report in Markdown format to standard output.
pub fn print_single_trip_markdown(report: SingleTripMarkdownReport<'_>) {
    let stdout = std::io::stdout();
    let mut handle = std::io::BufWriter::new(stdout.lock());
    let _ = write_single_trip_markdown(&mut handle, report);
}
