use todo_lib::manager::*;
use todo_lib::task::*;

// // Helper function to easily create a manager for a clean state in each test
// fn setup_manager() -> TaskManager {
//     TaskManager::new()
// }

// // --- TaskManager::new() ---

// #[test]
// fn test_new_manager_is_empty() {
//     let manager = setup_manager();
//     // **assert_eq!** is the main macro for checking results
//     assert_eq!(manager.task_count(), 0);
// }

// // --- TaskManager::new_task() ---

// #[test]
// fn test_new_task_adds_task_and_returns_id() {
//     let mut manager = setup_manager();
//     let id1 = manager.new_task("Buy groceries");
//     let id2 = manager.new_task("Walk the dog");

//     // Check if the task count increased
//     assert_eq!(manager.task_count(), 2);

//     // Check the returned IDs (assuming a simple sequential ID generation)
//     assert_eq!(id1, 1);
//     assert_eq!(id2, 2);

//     // Check the status of the new task (should be Active)
//     let task1 = manager.get_task(id1).unwrap();
//     assert_eq!(task1.0, "Buy groceries");
//     match task1.1 {
//         TaskStatus::Active => assert!(true),
//         _ => panic!("Task should be active"),
//     }
// }

// // --- TaskManager::finish() ---

// #[test]
// fn test_finish_task_successfully() {
//     let mut manager = setup_manager();
//     let id = manager.new_task("Complete project");

//     // The finish function should return Ok(())
//     let result = manager.finish(id);
//     assert!(result.is_ok());

//     // Verify the task status has changed to Complete
//     let task = manager.get_task(id).unwrap();
//     match task.1 {
//         TaskStatus::Complete(_) => assert!(true), // Passed
//         _ => panic!("Task status should be Complete"),
//     }
// }

// #[test]
// fn test_finish_task_with_missing_id() {
//     let mut manager = setup_manager();
//     // Try to finish a task that doesn't exist (e.g., ID 99)
//     let result = manager.finish(99);

//     // Check that it returned the expected TaskError::Missing
//     assert!(result.is_err());
//     // match re(result.unwrap_err(), TaskError::Missing);
// }

// // --- TaskManager::complete_tasks() and TaskManager::active_tasks() ---

// #[test]
// fn test_task_filtering_for_active_and_complete() {
//     let mut manager = setup_manager();
//     let active_id_1 = manager.new_task("Task 1 (Active)");
//     let complete_id_2 = manager.new_task("Task 2 (Complete)");
//     let complete_id_3 = manager.new_task("Task 3 (Complete)");
//     let active_id_4 = manager.new_task("Task 4 (Active)");

//     // Complete two tasks
//     manager.finish(complete_id_2).unwrap();
//     manager.finish(complete_id_3).unwrap();

//     let active = manager.active_tasks();
//     let completed = manager.complete_tasks();

//     // Check counts
//     assert_eq!(manager.task_count(), 4);
//     assert_eq!(active.len(), 2);
//     assert_eq!(completed.len(), 2);

//     // Check active tasks content
//     let expected_active: Vec<(u64, String)> = vec![
//         (active_id_1, "Task 1 (Active)".to_string()),
//         (active_id_4, "Task 4 (Active)".to_string()),
//     ];
//     // Note: Ordering in the returned Vec is not guaranteed by HashMap,
//     // so we sort to ensure a reliable comparison.
//     assert_eq!(
//         active
//             .iter()
//             .cloned()
//             .collect::<std::collections::HashSet<_>>(),
//         expected_active
//             .iter()
//             .cloned()
//             .collect::<std::collections::HashSet<_>>()
//     );

//     // Check completed tasks content
//     let expected_completed: Vec<(u64, String)> = vec![
//         (complete_id_2, "Task 2 (Complete)".to_string()),
//         (complete_id_3, "Task 3 (Complete)".to_string()),
//     ];
//     assert_eq!(
//         completed
//             .iter()
//             .cloned()
//             .collect::<std::collections::HashSet<_>>(),
//         expected_completed
//             .iter()
//             .cloned()
//             .collect::<std::collections::HashSet<_>>()
//     );
// }

// // --- TaskManager::task_count() ---

// #[test]
// fn test_task_count() {
//     let mut manager = setup_manager();
//     assert_eq!(manager.task_count(), 0);

//     manager.new_task("A");
//     assert_eq!(manager.task_count(), 1);

//     manager.new_task("B");
//     manager.new_task("C");
//     assert_eq!(manager.task_count(), 3);
// }
#[cfg(test)]
mod tests {
    use super::*; // Import all items from the outer module

    // A helper for fresh TaskManager instances
    fn setup_manager() -> TaskManager {
        TaskManager::new()
    }

    // --- TaskManager::new() and TaskManager::task_count() ---

    #[test]
    fn test_initial_state_and_count() {
        let manager = setup_manager();
        assert_eq!(
            manager.task_count(),
            0,
            "A new manager must have zero tasks."
        );
        assert!(
            manager.active_tasks().is_empty(),
            "Active tasks list should be empty."
        );
        assert!(
            manager.complete_tasks().is_empty(),
            "Complete tasks list should be empty."
        );
    }

    // --- TaskManager::new_task() ---

    #[test]
    fn test_new_task_sequential_ids_and_active_status() {
        let mut manager = setup_manager();
        let id_a = manager.new_task("First task");
        let id_b = manager.new_task("Second task");
        let id_c = manager.new_task("Third task");

        // Test sequential ID generation
        assert_eq!(id_a, 1, "First task ID should be 1.");
        assert_eq!(id_b, 2, "Second task ID should be 2.");
        assert_eq!(id_c, 3, "Third task ID should be 3.");
        assert_eq!(manager.task_count(), 3, "Total task count should be 3.");

        // Verify all tasks are initially Active
        let active_tasks = manager.active_tasks();
        assert_eq!(active_tasks.len(), 3);
        assert!(
            active_tasks.iter().any(|(id, _)| *id == id_c),
            "The last task must be active."
        );
    }

    // --- TaskManager::finish() ---

    #[test]
    fn test_finish_successful_state_change() {
        let mut manager = setup_manager();
        let id = manager.new_task("Task to complete");

        let result = manager.finish(id);
        assert!(result.is_ok(), "Finish should succeed for a new task.");

        // Verify the status change using get_task
        let task_result = manager.get_task(id);
        assert!(task_result.is_ok());
        let (title, status) = task_result.unwrap();
        assert_eq!(title, "Task to complete");
        match status {
            TaskStatus::Complete(_) => assert!(true),
            TaskStatus::Active => panic!("Task should be marked complete"),
        }
    }

    #[test]
    fn test_finish_on_non_existent_task() {
        let mut manager = setup_manager();
        let result = manager.finish(999);

        // Assert the specific error
        assert!(
            result.is_err(),
            "Finish on non-existent ID should return an error."
        );
        assert_eq!(result.unwrap_err(), TaskError::Missing);
    }

    #[test]
    fn test_finish_already_completed_task() {
        let mut manager = setup_manager();
        let id = manager.new_task("Double-check completion");

        // First completion is successful
        assert!(manager.finish(id).is_ok());

        // Second completion attempts to mark it again.
        // NOTE: Since Task::mark_complete doesn't currently check for AlraedyCompleted,
        // this test only ensures it doesn't fail for TaskError::Missing.
        // If you were to implement the check, the test below would need to be updated.
        let result = manager.finish(id);
        assert!(
            result.is_ok(),
            "Double-finish is currently permitted by Task::mark_complete()."
        );
    }

    // --- TaskManager::get_task() ---

    #[test]
    fn test_get_task_success() {
        let mut manager = setup_manager();
        let id = manager.new_task("Read The Rust Book");

        let (title, status) = manager.get_task(id).unwrap();
        assert_eq!(title, "Read The Rust Book");
        assert_eq!(status, TaskStatus::Active);

        // Test getting a completed task
        manager.finish(id).unwrap();
        let (title_c, status_c) = manager.get_task(id).unwrap();
        assert_eq!(title_c, "Read The Rust Book");
        assert!(matches!(status_c, TaskStatus::Complete(_)));
    }

    #[test]
    fn test_get_task_missing_error() {
        let manager = setup_manager();
        let result = manager.get_task(500);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), TaskError::Missing);
    }

    // --- TaskManager::complete_tasks() and TaskManager::active_tasks() ---

    #[test]
    fn test_filtering_with_mixed_statuses() {
        let mut manager = setup_manager();
        let id1 = manager.new_task("Active A");
        let id2 = manager.new_task("Complete B");
        let id3 = manager.new_task("Active C");
        let id4 = manager.new_task("Complete D");

        manager.finish(id2).unwrap();
        manager.finish(id4).unwrap();

        let active = manager.active_tasks();
        let completed = manager.complete_tasks();

        // 1. Check lengths
        assert_eq!(active.len(), 2, "Should have 2 active tasks.");
        assert_eq!(completed.len(), 2, "Should have 2 completed tasks.");

        // 2. Check active content (using HashSet for order-independent comparison)
        let expected_active: std::collections::HashSet<(u64, String)> =
            [(id1, "Active A".to_string()), (id3, "Active C".to_string())]
                .into_iter()
                .collect();
        let actual_active: std::collections::HashSet<(u64, String)> = active.into_iter().collect();
        assert_eq!(
            actual_active, expected_active,
            "Active tasks list mismatch."
        );

        // 3. Check completed content
        let expected_completed: std::collections::HashSet<(u64, String)> = [
            (id2, "Complete B".to_string()),
            (id4, "Complete D".to_string()),
        ]
        .into_iter()
        .collect();
        let actual_completed: std::collections::HashSet<(u64, String)> =
            completed.into_iter().collect();
        assert_eq!(
            actual_completed, expected_completed,
            "Completed tasks list mismatch."
        );
    }

    #[test]
    fn test_filtering_with_only_active_tasks() {
        let mut manager = setup_manager();
        manager.new_task("Only active 1");
        manager.new_task("Only active 2");

        assert_eq!(manager.active_tasks().len(), 2);
        assert!(
            manager.complete_tasks().is_empty(),
            "Completed list must be empty."
        );
    }

    #[test]
    fn test_filtering_with_only_completed_tasks() {
        let mut manager = setup_manager();
        let id1 = manager.new_task("Only complete 1");
        let id2 = manager.new_task("Only complete 2");
        manager.finish(id1).unwrap();
        manager.finish(id2).unwrap();

        assert_eq!(manager.complete_tasks().len(), 2);
        assert!(
            manager.active_tasks().is_empty(),
            "Active list must be empty."
        );
    }
}
