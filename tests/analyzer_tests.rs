use toll_optimizer::{
    DayType, Direction, analyze_trips_by_distance, analyze_trips_by_time,
    calculate_single_trip_cost, compare_trips_by_year, parse_trips,
};

#[test]
fn test_time_based_optimization_savings() {
    // A trip that falls into a peak timeslot but could be cheaper if shifted.
    // In 2025 (Aug 28 is a Thursday), 7:00 AM - 9:30 AM is peak.
    // Price at 7:00 AM slot (index 2) for Zone 1 (QEW) is 69.59.
    // Price at 6:00 AM slot (index 1) for Zone 1 (QEW) is 61.18.
    // Shifting to 6:59 AM (prev slot) should save money.
    let csv_lines = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"28 Aug 25\",\"7:30 AM\",\"QEW\",\"Appleby\",\"10.0\",\"10.00\",\"0.00\",\"0.00\"".to_string(),
    ];

    let parsed = parse_trips(csv_lines.join("\n").as_bytes());
    let analysis = analyze_trips_by_time(&parsed.trips);

    assert_eq!(analysis.len(), 1);
    let summary = &analysis[0];
    let centroid = &summary.centroids[0];

    // We expect some potential savings to be identified
    assert!(
        centroid.total_optimized_savings > 0.0,
        "Should have identified time-based savings for 7:30 AM trip"
    );
    assert!(centroid.optimization_advice.is_some());
}

#[test]
fn test_distance_based_optimization_savings() {
    // Eastbound: QEW (0) to Trafalgar (5)
    // If we exit at Neyagawa (4) instead, it might be cheaper?
    // Actually, the logic tries to shrink the trip by one interchange.
    let csv_lines = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"28 Aug 25\",\"10:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"5.00\",\"0.00\",\"0.00\"".to_string(),
    ];

    let parsed = parse_trips(csv_lines.join("\n").as_bytes());
    let analysis = analyze_trips_by_distance(&parsed.trips);

    assert_eq!(analysis.len(), 1);
    let summary = &analysis[0];
    let centroid = &summary.centroids[0];

    // Distance optimization should try to move Trafalgar back to Neyagawa
    // and check if it's cheaper.
    assert!(centroid.total_optimized_savings >= 0.0);
}

#[test]
fn test_multiple_transponders_grouping() {
    let csv_lines = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"PLATE_A\",\"Light vehicle\",\"28 Aug 25\",\"10:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"5.00\",\"0.00\",\"0.00\"".to_string(),
        "\"PLATE_B\",\"Light vehicle\",\"28 Aug 25\",\"11:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"5.00\",\"0.00\",\"0.00\"".to_string(),
    ];

    let parsed = parse_trips(csv_lines.join("\n").as_bytes());
    let analysis_time = analyze_trips_by_time(&parsed.trips);

    // Should have 2 summaries (one per transponder since direction is same)
    // Should have 2 summaries (one per transponder since direction is same)
    assert_eq!(analysis_time.len(), 2);
    let plates: Vec<_> = analysis_time.iter().map(|s| &s.transponder_plate).collect();
    assert!(plates.contains(&&"PLATE_A".to_string()));
    assert!(plates.contains(&&"PLATE_B".to_string()));
}

#[test]
fn test_weekday_vs_weekend_pricing() {
    // 28 Aug 25 is a Thursday
    let weekday_csv = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"28 Aug 25\",\"10:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"0.00\",\"0.00\",\"0.00\"".to_string(),
    ];
    let weekday_parsed = parse_trips(weekday_csv.join("\n").as_bytes());
    let weekday_trip = &weekday_parsed.trips[0].1[0];
    let (weekday_cost, _) = weekday_trip.calculate_cost().unwrap();

    // 30 Aug 25 is a Saturday
    let weekend_csv = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"30 Aug 25\",\"10:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"0.00\",\"0.00\",\"0.00\"".to_string(),
    ];
    let weekend_parsed = parse_trips(weekend_csv.join("\n").as_bytes());
    let weekend_trip = &weekend_parsed.trips[0].1[0];
    let (weekend_cost, _) = weekend_trip.calculate_cost().unwrap();

    println!("Weekday: {}, Weekend: {}", weekday_cost, weekend_cost);
    assert!(
        weekday_cost > weekend_cost,
        "Weekday base toll should be higher than weekend base toll"
    );
}

#[test]
fn test_year_boundary_pricing() {
    // Same trip on 28 Aug 2025 vs 28 Aug 2026. Because 28 Aug 26 is a Friday, both are weekdays.
    let year25_csv = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"28 Aug 25\",\"10:00 AM\",\"QEW\",\"Hwy404\",\"10.0\",\"0.00\",\"0.00\",\"0.00\"".to_string(),
    ];
    let year25_parsed = parse_trips(year25_csv.join("\n").as_bytes());
    let year25_trip = &year25_parsed.trips[0].1[0];
    let (cost_25, _) = year25_trip.calculate_cost().unwrap();

    let year26_csv = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"28 Aug 26\",\"10:00 AM\",\"QEW\",\"Hwy404\",\"10.0\",\"0.00\",\"0.00\",\"0.00\"".to_string(),
    ];
    let year26_parsed = parse_trips(year26_csv.join("\n").as_bytes());
    let year26_trip = &year26_parsed.trips[0].1[0];
    let (cost_26, _) = year26_trip.calculate_cost_2026().unwrap();

    println!("Cost 2025: {}, Cost 2026: {}", cost_25, cost_26);
    assert!(
        cost_26 > cost_25,
        "2026 toll pricing should be higher than 2025 pricing"
    );

    let (cost_27_from_25, _) = year25_trip.calculate_cost_for_year(2027).unwrap();
    let (cost_27_from_26, _) = year26_trip.calculate_cost_for_year(2027).unwrap();
    let (cost_25_from_26, _) = year26_trip.calculate_cost_for_year(2025).unwrap();
    assert!(
        cost_27_from_26 > cost_26,
        "2027 toll pricing should be higher than 2026 pricing"
    );
    assert!(
        cost_25_from_26 < cost_26,
        "2025 toll pricing should be lower than 2026 pricing"
    );
    assert!(
        (cost_27_from_25 - cost_27_from_26).abs() < 0.001,
        "calculate_cost_for_year should reprice identical weekday trips identically regardless of year"
    );
}

#[test]
fn test_compare_trips_by_year() {
    let header = "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"";

    // 2025 bill -> compares 2026 and 2027
    let parsed_2025 = parse_trips(
        format!(
            "{header}\n\"PLATE\",\"Light vehicle\",\"28 Aug 25\",\"10:00 AM\",\"QEW\",\"Hwy404\",\"10.0\",\"5.00\",\"1.00\",\"0.00\""
        )
        .as_bytes(),
    );
    let cmp_2025 = compare_trips_by_year(&parsed_2025.trips);
    let years_2025: Vec<u32> = cmp_2025.iter().map(|&(y, _)| y).collect();
    assert_eq!(years_2025, vec![2026, 2027]);
    assert!(cmp_2025[1].1 > cmp_2025[0].1);

    // 2026 bill -> compares 2025 and 2027
    let parsed_2026 = parse_trips(
        format!(
            "{header}\n\"PLATE\",\"Light vehicle\",\"28 Aug 26\",\"10:00 AM\",\"QEW\",\"Hwy404\",\"10.0\",\"5.00\",\"1.00\",\"0.00\""
        )
        .as_bytes(),
    );
    let cmp_2026 = compare_trips_by_year(&parsed_2026.trips);
    let years_2026: Vec<u32> = cmp_2026.iter().map(|&(y, _)| y).collect();
    assert_eq!(years_2026, vec![2025, 2027]);
    assert!(cmp_2026[1].1 > cmp_2026[0].1);

    // 2027 bill -> compares 2025 and 2026
    let parsed_2027 = parse_trips(
        format!(
            "{header}\n\"PLATE\",\"Light vehicle\",\"27 Aug 27\",\"10:00 AM\",\"QEW\",\"Hwy404\",\"10.0\",\"5.00\",\"1.00\",\"0.00\""
        )
        .as_bytes(),
    );
    let cmp_2027 = compare_trips_by_year(&parsed_2027.trips);
    let years_2027: Vec<u32> = cmp_2027.iter().map(|&(y, _)| y).collect();
    assert_eq!(years_2027, vec![2025, 2026]);
    assert!(cmp_2027[1].1 > cmp_2027[0].1);

    // Mixed-year bill (Dec 2025 + Jan 2026) -> compares all embedded years (2025, 2026, 2027)
    let parsed_mixed = parse_trips(
        format!(
            "{header}\n\"PLATE\",\"Light vehicle\",\"30 Dec 25\",\"10:00 AM\",\"QEW\",\"Hwy404\",\"10.0\",\"5.00\",\"1.00\",\"0.00\"\n\"PLATE\",\"Light vehicle\",\"05 Jan 26\",\"10:00 AM\",\"QEW\",\"Hwy404\",\"10.0\",\"5.00\",\"1.00\",\"0.00\""
        )
        .as_bytes(),
    );
    let cmp_mixed = compare_trips_by_year(&parsed_mixed.trips);
    let years_mixed: Vec<u32> = cmp_mixed.iter().map(|&(y, _)| y).collect();
    assert_eq!(years_mixed, vec![2025, 2026, 2027]);

    // Empty trips -> empty comparison
    assert!(compare_trips_by_year(&[]).is_empty());
}

#[test]
fn test_holiday_classification() {
    // 01 Jan 25 is a Wednesday, normally a weekday, but is a holiday.
    let holiday_csv = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"01 Jan 25\",\"10:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"0.00\",\"0.00\",\"0.00\"".to_string(),
    ];
    let holiday_parsed = parse_trips(holiday_csv.join("\n").as_bytes());
    let holiday_trip = &holiday_parsed.trips[0].1[0];
    let (holiday_cost, _) = holiday_trip.calculate_cost().unwrap();

    // Compare to weekend pricing
    let weekend_csv = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"04 Jan 25\",\"10:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"0.00\",\"0.00\",\"0.00\"".to_string(), // Saturday
    ];
    let weekend_parsed = parse_trips(weekend_csv.join("\n").as_bytes());
    let weekend_trip = &weekend_parsed.trips[0].1[0];
    let (weekend_cost, _) = weekend_trip.calculate_cost().unwrap();

    assert_eq!(
        holiday_cost, weekend_cost,
        "Holiday toll should match weekend toll calculation"
    );
}

#[test]
fn test_westbound_zone_boundary() {
    // Westbound goes in reverse order. Exit at QEW (which is index 0 in ACCESS_POINTS?).
    // Actually the access points might just be QEW -> Brock. Westbound is Brock -> QEW.
    let wb_csv = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        // Valid westbound trip that ends exactly at QEW or starts exactly at Brock
        "\"TEST_PLATE\",\"Light vehicle\",\"28 Aug 25\",\"10:00 AM\",\"Brock(Hwy7)\",\"QEW\",\"40.0\",\"0.00\",\"0.00\",\"0.00\"".to_string(),
    ];
    let wb_parsed = parse_trips(wb_csv.join("\n").as_bytes());
    let wb_analysis = analyze_trips_by_distance(&wb_parsed.trips);

    // Testing there was no panic, and that we have a result
    assert_eq!(wb_analysis.len(), 1);
}

#[test]
fn test_midnight_trip_parsing() {
    // 12:00 AM is midnight
    let midnight_csv = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"28 Aug 25\",\"12:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"0.00\",\"0.00\",\"0.00\"".to_string(),
    ];
    let midnight_parsed = parse_trips(midnight_csv.join("\n").as_bytes());

    // There should be 1 trip successfully parsed
    assert_eq!(
        midnight_parsed.trips.len(),
        1,
        "Midnight trip was not parsed successfully"
    );
    assert_eq!(midnight_parsed.trips[0].1.len(), 1);

    // Let's verify timeslot mapping
    let analysis = analyze_trips_by_time(&midnight_parsed.trips);
    assert_eq!(analysis.len(), 1);
    let summary = &analysis[0];
    let centroid = &summary.centroids[0];
    // In 2025, 12:00 AM slot is valid and the trip should be placed there
    assert_eq!(centroid.centroid_time, "12:00 AM");
}

#[test]
fn test_single_trip_cost_calculation() {
    use toll_optimizer::VehicleClass;

    // Test a known trip (McCowan to Hwy404, Westbound, Weekday morning 2026)
    // McCowan is index 34, Hwy404 is index 30.
    // Distance segments: 33 (1.93), 32 (2.078), 31 (1.029), 30 (0.997) -> approx 6.034 km?
    // Let's just verify the function returns a successful result and the direction is correct.
    let result = calculate_single_trip_cost(
        "McCowan",
        "Hwy404",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::LightVehicle,
    );

    assert!(result.is_ok());
    let (cost, dist, direction, day_type) = result.unwrap();
    assert!(cost > 0.0);
    assert!(dist > 0.0);
    assert_eq!(direction, Direction::Westbound);
    assert_eq!(day_type, DayType::Weekday);

    // Test case-insensitivity
    let result_caps = calculate_single_trip_cost(
        "MCCOWAN",
        "hwy404",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::LightVehicle,
    );
    assert!(result_caps.is_ok());
    assert_eq!(result_caps.unwrap().0, cost);
}

#[test]
fn test_identical_leading_commute_times() {
    let csv_lines = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"28 Aug 25\",\"8:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"5.00\",\"0.00\",\"0.00\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"29 Aug 25\",\"8:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"5.00\",\"0.00\",\"0.00\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"30 Aug 25\",\"8:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"5.00\",\"0.00\",\"0.00\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"31 Aug 25\",\"5:00 PM\",\"QEW\",\"Trafalgar\",\"10.0\",\"5.00\",\"0.00\",\"0.00\"".to_string(),
    ];

    let parsed = parse_trips(csv_lines.join("\n").as_bytes());
    let analysis = analyze_trips_by_time(&parsed.trips);

    assert_eq!(analysis.len(), 1);
    let summary = &analysis[0];
    // Both 8:00 AM and 5:00 PM clusters should be discovered
    assert_eq!(summary.centroids.len(), 2);
    let times: Vec<_> = summary
        .centroids
        .iter()
        .map(|c| c.centroid_time.as_str())
        .collect();
    assert!(times.contains(&"8:00 AM"));
    assert!(times.contains(&"5:00 PM"));
}

#[test]
fn test_two_disparate_trips_retained() {
    let csv_lines = vec![
        "\"Transponder/Plate Number\",\"Vehicle Class\",\"Date of Trip\",\"Entry Time\",\"Entry Point\",\"Exit Point\",\"Distance (km)\",\"Toll Charge ($)\",\"Trip Toll Charge ($)\",\"Camera Charge ($)\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"28 Aug 25\",\"8:00 AM\",\"QEW\",\"Trafalgar\",\"10.0\",\"5.00\",\"0.00\",\"0.00\"".to_string(),
        "\"TEST_PLATE\",\"Light vehicle\",\"28 Aug 25\",\"5:00 PM\",\"QEW\",\"Trafalgar\",\"10.0\",\"5.00\",\"0.00\",\"0.00\"".to_string(),
    ];

    let parsed = parse_trips(csv_lines.join("\n").as_bytes());
    let analysis = analyze_trips_by_time(&parsed.trips);

    assert_eq!(analysis.len(), 1);
    let summary = &analysis[0];
    // Both disparate trips should be retained in clusters
    let total_trips: usize = summary.centroids.iter().map(|c| c.trips.len()).sum();
    assert_eq!(
        total_trips, 2,
        "Both morning and evening trips should be retained in clusters"
    );
}

#[test]
fn test_get_pricing_year_difference() {
    let p_2025 = toll_optimizer::get_pricing(
        "2025-08-28",
        "10:00 AM",
        toll_optimizer::VehicleClass::LightVehicle,
    )
    .unwrap();
    let p_2026 = toll_optimizer::get_pricing(
        "2026-08-28",
        "10:00 AM",
        toll_optimizer::VehicleClass::LightVehicle,
    )
    .unwrap();
    let p_2027 = toll_optimizer::get_pricing(
        "2027-08-27",
        "10:00 AM",
        toll_optimizer::VehicleClass::LightVehicle,
    )
    .unwrap();

    assert!(
        p_2026.current.average_eb > p_2025.current.average_eb,
        "2026 EB average rate should be higher than 2025"
    );
    assert!(
        p_2026.current.average_wb > p_2025.current.average_wb,
        "2026 WB average rate should be higher than 2025"
    );
    assert!(
        p_2027.current.average_eb > p_2026.current.average_eb,
        "2027 EB average rate should be higher than 2026"
    );
    assert!(
        p_2027.current.average_wb > p_2026.current.average_wb,
        "2027 WB average rate should be higher than 2026"
    );

    // Check 2027 midday 12:30 PM timeslot in get_pricing
    let p_2027_midday = toll_optimizer::get_pricing(
        "2027-08-27",
        "01:00 PM",
        toll_optimizer::VehicleClass::LightVehicle,
    )
    .unwrap();
    assert_eq!(p_2027_midday.current.timeslot, "12:30 PM");
    assert_eq!(p_2027_midday.next.timeslot, "2:30 PM");
}

#[test]
fn test_get_pricing_midnight_rollover_year_boundary() {
    let pricing = toll_optimizer::get_pricing(
        "2025-12-31",
        "11:30 PM",
        toll_optimizer::VehicleClass::LightVehicle,
    )
    .unwrap();

    assert_eq!(pricing.current.timeslot, "7:00 PM");
    assert_eq!(pricing.next.timeslot, "8:30 AM");
}
