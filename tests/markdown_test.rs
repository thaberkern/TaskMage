use taskmage::domain::{Priority, Task};
use taskmage::{parse, serialize};

#[test]
fn test_parse_simple_tasks() {
    let md = "- [ ] Open task <!-- id: t-1 -->\n- [x] Done task <!-- id: t-2 -->\n";
    let doc = parse(md);

    assert_eq!(doc.tasks().len(), 2);

    let t1 = doc.find_task("t-1").expect("task 1 not found");
    assert_eq!(t1.title, "Open task");
    assert!(!t1.completed);
    assert_eq!(t1.priority, Priority::None);
    assert!(t1.tags.is_empty());

    let t2 = doc.find_task("t-2").expect("task 2 not found");
    assert_eq!(t2.title, "Done task");
    assert!(t2.completed);
}

#[test]
fn test_parse_metadata_priority_and_tags() {
    let md = "- [ ] Refactor engine #rust #backend !high <!-- id: t-10 -->\n- [ ] Clean up logs #dev !low <!-- id: t-11 -->\n- [ ] Normal task !medium <!-- id: t-12 -->\n";
    let doc = parse(md);

    let t1 = doc.find_task("t-10").expect("task 10 not found");
    assert_eq!(t1.title, "Refactor engine");
    assert_eq!(t1.priority, Priority::High);
    assert_eq!(t1.tags, vec!["rust", "backend"]);

    let t2 = doc.find_task("t-11").expect("task 11 not found");
    assert_eq!(t2.title, "Clean up logs");
    assert_eq!(t2.priority, Priority::Low);
    assert_eq!(t2.tags, vec!["dev"]);

    let t3 = doc.find_task("t-12").expect("task 12 not found");
    assert_eq!(t3.priority, Priority::Medium);
}

#[test]
fn test_parse_indented_multiline_notes() {
    let md = "- [ ] Implement TUI #ui !high <!-- id: t-20 -->\n  First line of notes.\n  Second line with details.\n- [ ] Next task <!-- id: t-21 -->\n";
    let doc = parse(md);

    let t = doc.find_task("t-20").expect("task 20 not found");
    assert_eq!(t.title, "Implement TUI");
    assert_eq!(t.notes, "First line of notes.\nSecond line with details.");

    let t_next = doc.find_task("t-21").expect("task 21 not found");
    assert_eq!(t_next.notes, "");
}

#[test]
fn test_sections_and_headings_preservation() {
    let md = "# Project Title\n\nIntroductory text paragraph.\n\n## Sprint 1\n- [ ] Task in sprint 1 <!-- id: s-1 -->\n\n## Sprint 2\n- [x] Task in sprint 2 <!-- id: s-2 -->\n";
    let doc = parse(md);

    assert_eq!(
        doc.sections(),
        vec!["Project Title", "Sprint 1", "Sprint 2"]
    );

    let t1 = doc.find_task("s-1").unwrap();
    assert_eq!(t1.section.as_deref(), Some("Sprint 1"));

    let t2 = doc.find_task("s-2").unwrap();
    assert_eq!(t2.section.as_deref(), Some("Sprint 2"));
}

#[test]
fn test_serialization_and_roundtrip() {
    let md = "# Project\n\n## Backlog\n- [ ] Design feature #arch !high <!-- id: t-1 -->\n  Detailed architectural explanation.\n- [x] Initial setup !low <!-- id: t-2 -->\n";
    let doc = parse(md);
    let serialized = serialize(&doc);

    let doc2 = parse(&serialized);
    assert_eq!(doc.tasks().len(), doc2.tasks().len());

    let t1_orig = doc.find_task("t-1").unwrap();
    let t1_round = doc2.find_task("t-1").unwrap();
    assert_eq!(t1_orig, t1_round);

    let t2_orig = doc.find_task("t-2").unwrap();
    let t2_round = doc2.find_task("t-2").unwrap();
    assert_eq!(t2_orig, t2_round);
}

#[test]
fn test_auto_id_generation_when_missing() {
    let md = "- [ ] New task without ID #fast !high\n";
    let doc = parse(md);

    assert_eq!(doc.tasks().len(), 1);
    assert!(doc.tasks()[0].id.is_empty());

    let serialized = serialize(&doc);
    assert!(serialized.contains("<!-- id: t-"));

    let doc2 = parse(&serialized);
    assert!(!doc2.tasks()[0].id.is_empty());
    assert_eq!(doc2.tasks()[0].title, "New task without ID");
    assert_eq!(doc2.tasks()[0].priority, Priority::High);
    assert_eq!(doc2.tasks()[0].tags, vec!["fast"]);
}

#[test]
fn test_document_mutations() {
    let md = "## Backlog\n- [ ] Task 1 <!-- id: 1 -->\n- [ ] Task 2 <!-- id: 2 -->\n";
    let mut doc = parse(md);

    // Toggle task
    assert!(doc.toggle_task("1"));
    assert!(doc.find_task("1").unwrap().completed);

    // Update task
    let mut updated = doc.find_task("2").unwrap().clone();
    updated.title = "Task 2 renamed".to_string();
    updated.priority = Priority::High;
    assert!(doc.update_task(updated));
    assert_eq!(doc.find_task("2").unwrap().title, "Task 2 renamed");
    assert_eq!(doc.find_task("2").unwrap().priority, Priority::High);

    // Add new task to section
    let new_task = Task::new("Task 3")
        .with_id("3")
        .with_priority(Priority::Medium);
    doc.add_task(new_task, Some("Backlog"));
    assert_eq!(doc.tasks().len(), 3);
    assert_eq!(doc.find_task("3").unwrap().title, "Task 3");

    // Remove task
    assert!(doc.remove_task("1"));
    assert_eq!(doc.tasks().len(), 2);
    assert!(doc.find_task("1").is_none());
}

#[test]
fn test_parse_and_serialize_custom_status() {
    let md = "- [ ] Custom workflow task @status(\"In Umsetzung\") #dev !high <!-- id: t-99 -->\n";
    let doc = parse(md);

    let t = doc.find_task("t-99").expect("task t-99 not found");
    assert_eq!(t.title, "Custom workflow task");
    assert_eq!(t.status.as_str(), "In Umsetzung");
    assert!(!t.completed);

    let serialized = serialize(&doc);
    assert!(serialized.contains("@status(\"In Umsetzung\")"));

    let doc2 = parse(&serialized);
    let t2 = doc2.find_task("t-99").unwrap();
    assert_eq!(t2.status.as_str(), "In Umsetzung");
    assert!(!t2.completed);
}

#[test]
fn test_completed_and_status_decoupled() {
    // Both completed [x] and open [ ] tasks can have any custom workflow status
    let md = "- [x] Done in progress @status(\"In Umsetzung\") <!-- id: d-1 -->\n";
    let mut doc = parse(md);

    let t = doc.find_task("d-1").unwrap();
    assert!(t.completed);
    assert_eq!(t.status.as_str(), "In Umsetzung");

    // Toggling completion does NOT change workflow status
    doc.toggle_task("d-1");
    let t_toggled = doc.find_task("d-1").unwrap();
    assert!(!t_toggled.completed);
    assert_eq!(t_toggled.status.as_str(), "In Umsetzung");

    let serialized = serialize(&doc);
    assert!(serialized.contains("- [ ] Done in progress"));
    assert!(serialized.contains("@status(\"In Umsetzung\")"));
}

#[test]
fn test_parse_and_serialize_due_date() {
    let md = "- [ ] Urgent fix @due(2026-12-31) !high <!-- id: t-due -->\n";
    let doc = parse(md);

    let t = doc.find_task("t-due").expect("task t-due not found");
    assert_eq!(t.title, "Urgent fix");
    assert_eq!(t.due_date.as_deref(), Some("2026-12-31"));

    let serialized = serialize(&doc);
    assert!(serialized.contains("@due(2026-12-31)"));

    let doc2 = parse(&serialized);
    let t2 = doc2.find_task("t-due").unwrap();
    assert_eq!(t2.due_date.as_deref(), Some("2026-12-31"));
}

#[test]
fn test_three_tier_sorting_order() {
    let md = r#"
- [ ] Task Open Low with Date @due(2026-12-05) !low <!-- id: t-low-due -->
- [x] Task Done High with Date @due(2026-12-01) !high <!-- id: t-done-high -->
- [ ] Task Open High Late Date @due(2026-12-15) !high <!-- id: t-high-late -->
- [ ] Task Open High No Date !high <!-- id: t-high-nodate -->
- [ ] Task Open High Early Date @due(2026-12-01) !high <!-- id: t-high-early -->
- [ ] Task Open Med No Date !medium <!-- id: t-med-nodate -->
"#;

    let doc = parse(md);
    let sorted = doc.sorted_tasks();
    let sorted_ids: Vec<&str> = sorted.iter().map(|t| t.id.as_str()).collect();

    assert_eq!(
        sorted_ids,
        vec![
            "t-high-early",  // 1. Open, High, earliest date (2026-12-01)
            "t-high-late",   // 2. Open, High, later date (2026-12-15)
            "t-high-nodate", // 3. Open, High, no date
            "t-med-nodate",  // 4. Open, Medium, no date
            "t-low-due",     // 5. Open, Low, with date (2026-12-05)
            "t-done-high",   // 6. Done (at the bottom despite High priority)
        ]
    );
}
