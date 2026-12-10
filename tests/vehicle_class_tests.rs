use toll_optimizer::{DayType, Direction, VehicleClass, calculate_single_trip_cost};

#[test]
fn test_medium_vehicle_cost() {
    let result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::MediumVehicle,
    );

    assert!(result.is_ok());
    let (cost, dist, direction, day_type) = result.unwrap();
    assert!(cost > 0.0);
    assert!(dist > 0.0);
    assert_eq!(direction, Direction::Eastbound);
    assert_eq!(day_type, DayType::Weekday);

    // Compare with Light Vehicle
    let light_result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::LightVehicle,
    )
    .unwrap();

    assert!(
        cost > light_result.0,
        "Medium vehicle should be more expensive than light vehicle"
    );
}

#[test]
fn test_motorcycle_cost() {
    let result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::Motorcycle,
    );

    assert!(result.is_ok());
    let (cost, dist, direction, day_type) = result.unwrap();
    assert!(cost > 0.0);
    assert!(dist > 0.0);
    assert_eq!(direction, Direction::Eastbound);
    assert_eq!(day_type, DayType::Weekday);

    // Motorcycle in 407 ETR is usually cheaper than light vehicle.
    let light_result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::LightVehicle,
    )
    .unwrap();

    assert!(
        cost < light_result.0,
        "Motorcycle should be cheaper than light vehicle on 407 ETR"
    );
}

#[test]
fn test_heavy_single_unit_cost() {
    let result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::HeavySingleUnit,
    );

    assert!(result.is_ok());
    let (cost, dist, direction, day_type) = result.unwrap();
    assert!(cost > 0.0);
    assert!(dist > 0.0);
    assert_eq!(direction, Direction::Eastbound);
    assert_eq!(day_type, DayType::Weekday);

    // Compare with Medium Vehicle
    let medium_result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::MediumVehicle,
    )
    .unwrap();

    assert!(
        cost > medium_result.0,
        "Heavy single unit should be more expensive than medium vehicle"
    );
}

#[test]
fn test_heavy_multiple_unit_cost() {
    let result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::HeavyMultipleUnit,
    );

    assert!(result.is_ok());
    let (cost, dist, direction, day_type) = result.unwrap();
    assert!(cost > 0.0);
    assert!(dist > 0.0);
    assert_eq!(direction, Direction::Eastbound);
    assert_eq!(day_type, DayType::Weekday);

    // Compare with Heavy Single Unit
    let heavy_single_result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::HeavySingleUnit,
    )
    .unwrap();

    assert!(
        cost > heavy_single_result.0,
        "Heavy multiple unit should be more expensive than heavy single unit"
    );
}

#[test]
fn test_heavy_vehicle_weekend_cost() {
    // 30 Aug 25 is a Saturday
    let result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2025-08-30",
        "10:00 AM",
        VehicleClass::HeavyMultipleUnit,
    )
    .unwrap();

    let weekday_result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2025-08-28", // Thursday
        "10:00 AM",
        VehicleClass::HeavyMultipleUnit,
    )
    .unwrap();

    assert!(
        weekday_result.0 > result.0,
        "Heavy multiple unit weekday cost should be higher than weekend cost"
    );
}

#[test]
fn test_motorcycle_holiday_cost() {
    // 01 Jan 26 is a Thursday, normally a weekday, but is a holiday.
    let result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-01-01",
        "10:00 AM",
        VehicleClass::Motorcycle,
    )
    .unwrap();

    let weekend_result = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-01-04", // Sunday
        "10:00 AM",
        VehicleClass::Motorcycle,
    )
    .unwrap();

    assert_eq!(
        result.0, weekend_result.0,
        "Motorcycle holiday cost should match weekend cost"
    );
}

#[test]
fn test_vehicle_class_from_str() {
    assert_eq!(
        "Light vehicle".parse::<VehicleClass>().ok(),
        Some(VehicleClass::LightVehicle)
    );
    assert_eq!(
        "Medium Vehicle".parse::<VehicleClass>().ok(),
        Some(VehicleClass::MediumVehicle)
    );
    assert_eq!(
        "Heavy Single Unit".parse::<VehicleClass>().ok(),
        Some(VehicleClass::HeavySingleUnit)
    );
    assert_eq!(
        "Heavy Multiple Unit".parse::<VehicleClass>().ok(),
        Some(VehicleClass::HeavyMultipleUnit)
    );
    assert_eq!(
        "Motorcycle".parse::<VehicleClass>().ok(),
        Some(VehicleClass::Motorcycle)
    );
    assert!("Unknown".parse::<VehicleClass>().is_err());
}

#[test]
fn test_motorcycle_2027_rates_and_midday_timeslot() {
    // 2027-05-12 is a Wednesday (Weekday).
    let (cost_2027_eb, _, dir_eb, dt_eb) = calculate_single_trip_cost(
        "Hwy427",
        "Hwy400",
        "2027-05-12",
        "01:00 PM",
        VehicleClass::Motorcycle,
    )
    .unwrap();
    assert_eq!(dir_eb, Direction::Eastbound);
    assert_eq!(dt_eb, DayType::Weekday);

    // At 11:00 AM (10:30 AM slot), Zone 7 EB rate is 73.67¢/km vs 76.12¢/km in the new 12:30 PM slot.
    let (cost_2027_11am, _, _, _) = calculate_single_trip_cost(
        "Hwy427",
        "Hwy400",
        "2027-05-12",
        "11:00 AM",
        VehicleClass::Motorcycle,
    )
    .unwrap();
    assert!(
        cost_2027_eb > cost_2027_11am,
        "2027 12:30 PM midday slot should reflect higher Zone 7 EB motorcycle rate than 10:30 AM slot"
    );

    // 2027-03-26 is Good Friday (Ontario statutory holiday) -> matches Saturday 2027-03-27.
    let (holiday_wb, _, dir_wb, dt_hol) = calculate_single_trip_cost(
        "McCowan",
        "Hwy404",
        "2027-03-26",
        "10:30 AM",
        VehicleClass::Motorcycle,
    )
    .unwrap();
    let (weekend_wb, _, _, dt_wknd) = calculate_single_trip_cost(
        "McCowan",
        "Hwy404",
        "2027-03-27",
        "10:30 AM",
        VehicleClass::Motorcycle,
    )
    .unwrap();
    assert_eq!(dir_wb, Direction::Westbound);
    assert_eq!(dt_hol, DayType::Holiday);
    assert_eq!(dt_wknd, DayType::Weekend);
    assert_eq!(holiday_wb, weekend_wb);
}

#[test]
fn test_light_vehicle_2027_rates() {
    let (cost_2027, _, dir, dt) = calculate_single_trip_cost(
        "McCowan",
        "Hwy404",
        "2027-05-12",
        "08:00 AM",
        VehicleClass::LightVehicle,
    )
    .unwrap();
    let (cost_2026, _, _, _) = calculate_single_trip_cost(
        "McCowan",
        "Hwy404",
        "2026-05-12",
        "08:00 AM",
        VehicleClass::LightVehicle,
    )
    .unwrap();
    assert_eq!(dir, Direction::Westbound);
    assert_eq!(dt, DayType::Weekday);
    assert!(
        cost_2027 > cost_2026,
        "2027 light vehicle cost should exceed 2026 cost"
    );

    // McCowan -> Hwy404 is 7.252 km in WB Zone 10; at 7 a.m. 2027 rate is 74.76¢/km -> $5.4215952
    assert!((cost_2027 - 7.252 * 0.7476).abs() < 0.001);

    // Holiday parity in 2027 (New Year's Day, Friday Jan 1, 2027 vs Saturday Jan 2, 2027)
    let (holiday_eb, _, _, _) = calculate_single_trip_cost(
        "QEW",
        "Hwy404",
        "2027-01-01",
        "10:30 AM",
        VehicleClass::LightVehicle,
    )
    .unwrap();
    let (weekend_eb, _, _, _) = calculate_single_trip_cost(
        "QEW",
        "Hwy404",
        "2027-01-02",
        "10:30 AM",
        VehicleClass::LightVehicle,
    )
    .unwrap();
    assert_eq!(holiday_eb, weekend_eb);
}

#[test]
fn test_medium_vehicle_2027_rates() {
    let (medium_2027, _, dir, dt) = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2027-05-12",
        "01:00 PM",
        VehicleClass::MediumVehicle,
    )
    .unwrap();
    let (light_2027, _, _, _) = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2027-05-12",
        "01:00 PM",
        VehicleClass::LightVehicle,
    )
    .unwrap();
    let (medium_2026, _, _, _) = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "01:00 PM",
        VehicleClass::MediumVehicle,
    )
    .unwrap();
    assert_eq!(dir, Direction::Eastbound);
    assert_eq!(dt, DayType::Weekday);
    assert!(medium_2027 > light_2027);
    assert!(medium_2027 > medium_2026);
}

#[test]
fn test_heavy_single_unit_2027_rates() {
    let (hsu_2027, _, dir, dt) = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2027-05-12",
        "01:00 PM",
        VehicleClass::HeavySingleUnit,
    )
    .unwrap();
    let (medium_2027, _, _, _) = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2027-05-12",
        "01:00 PM",
        VehicleClass::MediumVehicle,
    )
    .unwrap();
    let (hsu_2026, _, _, _) = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "01:00 PM",
        VehicleClass::HeavySingleUnit,
    )
    .unwrap();
    assert_eq!(dir, Direction::Eastbound);
    assert_eq!(dt, DayType::Weekday);
    assert!(hsu_2027 > medium_2027);
    assert!(hsu_2027 > hsu_2026);
}

#[test]
fn test_heavy_multiple_unit_2027_rates() {
    let (hmu_2027, _, dir, dt) = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2027-05-12",
        "01:00 PM",
        VehicleClass::HeavyMultipleUnit,
    )
    .unwrap();
    let (hsu_2027, _, _, _) = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2027-05-12",
        "01:00 PM",
        VehicleClass::HeavySingleUnit,
    )
    .unwrap();
    let (hmu_2026, _, _, _) = calculate_single_trip_cost(
        "QEW",
        "Trafalgar",
        "2026-05-12",
        "01:00 PM",
        VehicleClass::HeavyMultipleUnit,
    )
    .unwrap();
    assert_eq!(dir, Direction::Eastbound);
    assert_eq!(dt, DayType::Weekday);
    assert!(hmu_2027 > hsu_2027);
    assert!(hmu_2027 > hmu_2026);
}
