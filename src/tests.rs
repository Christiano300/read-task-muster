use std::fs::File;
use std::io::Write;

use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_task() -> Task {
        Task::new(1, "Write Rust tests".to_string(), 3)
    }

    #[test]
    fn test_task_new_and_display() {
        let task = Task::new(1, "Example".to_string(), 2);
        assert!(task.display().contains("Example"));
    }

    #[test]
    fn test_set_status_changes_status() {
        let mut task = sample_task();
        task.set_status(TaskStatus::InProgress);
        assert!(task.display().contains("InProgress"));
    }

    #[test]
    fn test_load_tasks_from_file() {
        let file_path = "test_tasks.txt";
        let mut file = File::create(file_path).unwrap();
        writeln!(file, "1;Do laundry;3;Todo").unwrap();
        writeln!(file, "2;Submit exam;5;InProgress").unwrap();
        writeln!(file, "3;Clean room;2;Done;1,2").unwrap();

        let tasks = load_tasks_from_file_variante1(file_path).unwrap();
        assert_eq!(tasks.len(), 3);
        assert!(tasks[0].display().contains("Do laundry"));

        std::fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn test_count_done_tasks() {
        let mut tasks = Vec::new();
        let mut t1 = Task::new(1, "Test1".to_string(), 1);
        let mut t2 = Task::new(2, "Test2".to_string(), 1);
        let mut t3 = Task::new(3, "Test3".to_string(), 1);
        t1.set_status(TaskStatus::Done);
        t2.set_status(TaskStatus::InProgress);
        t3.set_status(TaskStatus::Done);
        tasks.push(t1);
        tasks.push(t2);
        tasks.push(t3);
        assert_eq!(count_done_tasks(&tasks), 2);
    }

    #[test]
    fn test_load_tasks_from_file_with_invalid_lines_throws() {
        use std::io::Write;

        let file_path = "test_invalid_tasks.txt";
        let mut file = File::create(file_path).unwrap();
        writeln!(file, "1;Do laundry;3;Todo").unwrap();
        writeln!(file, "1;Submit exam;5;InProgress").unwrap();

        let res = load_tasks_from_file_variante1(file_path);
        assert!(res.is_err(), "Expected an error for malformed input");

        std::fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn test_load_tasks_from_file_with_dups_throws() {
        use std::io::Write;

        let file_path = "test_invalid_tasks_dups.txt";
        let mut file = File::create(file_path).unwrap();

        writeln!(file, "1;Do laundry;3").unwrap();
        writeln!(file, "abc;Broken id;2;Todo").unwrap();
        writeln!(file, "2;Weird priority;high;Todo").unwrap();
        writeln!(file, "3;Unknown status;2;AlmostDone").unwrap();

        let res = load_tasks_from_file_variante1(file_path);
        println!("{:?}", res);
        assert!(res.is_err(), "Expected an error for malformed input");

        std::fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn find_circular_deps() {
        let mut tasks = Vec::new();
        let t1 = Task::new_with_deps(1, "Test1".to_string(), 1, &vec![2]);
        let t2 = Task::new_with_deps(2, "Test2".to_string(), 1, &vec![3]);
        let t3 = Task::new_with_deps(3, "Test3".to_string(), 1, &vec![1]);
        tasks.push(t1);
        tasks.push(t2);
        tasks.push(t3);

        let res = check_circular_deps(&tasks);
        assert!(res.is_some(), "Expected an cycle");
    }

    #[test]
    fn no_circular_deps() {
        let mut tasks = Vec::new();
        let t1 = Task::new_with_deps(1, "Task1".to_string(), 1, &vec![2]);
        let t2 = Task::new_with_deps(2, "Task2".to_string(), 1, &vec![3]);
        let t3 = Task::new_with_deps(3, "Task3".to_string(), 1, &vec![]);
        tasks.push(t1);
        tasks.push(t2);
        tasks.push(t3);

        let res = check_circular_deps(&tasks);
        assert!(res.is_none(), "Expected no cycle");
    }

    #[test]
    fn simple_two_task_cycle() {
        let mut tasks = Vec::new();
        let t1 = Task::new_with_deps(1, "Task1".to_string(), 1, &vec![2]);
        let t2 = Task::new_with_deps(2, "Task2".to_string(), 1, &vec![1]);
        tasks.push(t1);
        tasks.push(t2);

        let res = check_circular_deps(&tasks);
        assert!(res.is_some(), "Expected a 2-task cycle (1 <-> 2)");
    }

    #[test]
    fn longer_cycle_three_tasks() {
        let mut tasks = Vec::new();
        let t1 = Task::new_with_deps(1, "Task1".to_string(), 1, &vec![2]);
        let t2 = Task::new_with_deps(2, "Task2".to_string(), 1, &vec![3]);
        let t3 = Task::new_with_deps(3, "Task3".to_string(), 1, &vec![1]);
        tasks.push(t1);
        tasks.push(t2);
        tasks.push(t3);

        let res = check_circular_deps(&tasks);
        assert!(res.is_some(), "Expected a 3-task cycle (1 -> 2 -> 3 -> 1)");
    }

    #[test]
    fn self_referencing_task() {
        let mut tasks = Vec::new();
        let t1 = Task::new_with_deps(1, "Self".to_string(), 1, &vec![1]);
        tasks.push(t1);

        let res = check_circular_deps(&tasks);
        assert!(res.is_some(), "Expected a self-dependency cycle (1 -> 1)");
    }

    #[test]
    fn multiple_chains_one_cycle() {
        let mut tasks = Vec::new();
        let t1 = Task::new_with_deps(1, "A".to_string(), 1, &vec![2]);
        let t2 = Task::new_with_deps(2, "B".to_string(), 1, &vec![]);
        let t3 = Task::new_with_deps(3, "C".to_string(), 1, &vec![4]);
        let t4 = Task::new_with_deps(4, "D".to_string(), 1, &vec![5]);
        let t5 = Task::new_with_deps(5, "E".to_string(), 1, &vec![3]);
        tasks.push(t1);
        tasks.push(t2);
        tasks.push(t3);
        tasks.push(t4);
        tasks.push(t5);

        let res = check_circular_deps(&tasks);
        assert!(res.is_some(), "Expected a cycle between tasks 3,4,5");
    }

    #[test]
    fn disconnected_tasks_no_cycle() {
        let mut tasks = Vec::new();
        let t1 = Task::new_with_deps(1, "Alpha".to_string(), 1, &vec![]);
        let t2 = Task::new_with_deps(2, "Beta".to_string(), 1, &vec![]);
        let t3 = Task::new_with_deps(3, "Gamma".to_string(), 1, &vec![]);
        tasks.push(t1);
        tasks.push(t2);
        tasks.push(t3);

        let res = check_circular_deps(&tasks);
        assert!(res.is_none(), "Expected no cycles in independent tasks");
    }
}
