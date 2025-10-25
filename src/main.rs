use std::collections::HashSet;
use std::fmt::Display;
use std::fs;

#[cfg(test)]
mod tests;

#[derive(Debug, PartialEq, Eq)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}

#[derive(Debug)]
pub enum TaskError {
    //FIXME
    ParseError,
    FileError,
    MissingColumn,
    InvalidStatus,
    DuplicateIds,
}

#[derive(Debug)]
pub struct Task {
    id: u32,
    description: String,
    depends: Vec<u32>,
    priority: u8,
    status: TaskStatus,
}

impl Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // VARIANTE 1:
        let txt = match self {
            TaskStatus::Todo => "Todo",
            TaskStatus::InProgress => "InProgress",
            TaskStatus::Done => "Done",
        };
        f.write_str(txt) // this is neede for println{"{}", TaskStatus}
    }
}

impl Task {
    pub fn new(id: u32, description: String, priority: u8) -> Self {
        // VARIANTE 1:
        Self {
            id,
            description,
            priority,
            depends: vec![],
            status: TaskStatus::Todo,
        }
    }

    pub fn new_with_deps(id: u32, description: String, priority: u8, depends: &[u32]) -> Self {
        Self {
            id,
            description,
            priority,
            depends: Vec::from(depends),
            status: TaskStatus::Todo,
        }
    }

    pub fn set_status(&mut self, new_status: TaskStatus) {
        self.status = new_status;
    }

    pub fn display(&self) -> String {
        format!(
            "Task {} is {}, Priority {}",
            self.description, self.status, self.priority
        )
    }
}

pub fn load_tasks_from_file_variante1(path: &str) -> Result<Vec<Task>, TaskError> {
    // read the lines - handle the error (.map_err(|val| expression) might come in handy)
    let content = fs::read_to_string(path).map_err(|_| TaskError::FileError)?;
    // VARIANTE 1:
    let mut tasks = vec![];
    for line in content.lines() {
        let mut parts = line.split(";");
        let Some(id) = parts.next() else {
            return Err(TaskError::MissingColumn);
        };
        // map_err ist zwar nicht die minimale Lösung aber oben steht eine explizite Erklärung
        let id: u32 = id.parse().map_err(|_| TaskError::ParseError)?;
        let Some(description) = parts.next() else {
            return Err(TaskError::MissingColumn);
        };
        let Some(priority) = parts.next() else {
            return Err(TaskError::MissingColumn);
        };
        let priority: u8 = priority.parse().map_err(|_| TaskError::ParseError)?;
        let Some(status) = parts.next() else {
            return Err(TaskError::MissingColumn);
        };
        let status = match status {
            "Todo" => TaskStatus::Todo,
            "InProgress" => TaskStatus::InProgress,
            "Done" => TaskStatus::Done,
            _ => return Err(TaskError::InvalidStatus),
        };
        if let Some(depends) = parts.next() {
            let mut dependencies = vec![];
            for d in depends.split(",") {
                let d: u32 = d.parse().map_err(|_| TaskError::ParseError)?;
                dependencies.push(d);
            }
            let mut task =
                Task::new_with_deps(id, description.to_string(), priority, &dependencies);
            task.set_status(status);
            tasks.push(task);
        } else {
            let mut task = Task::new(id, description.to_string(), priority);
            task.set_status(status);
            tasks.push(task);
        }
    }
    let mut ids = HashSet::new();
    for task in tasks.iter() {
        if ids.contains(&task.id) {
            return Err(TaskError::DuplicateIds);
        }
        ids.insert(task.id);
    }
    Ok(tasks)
}

#[allow(unused)]
pub fn load_tasks_from_file_variante2(path: &str) -> Result<Vec<Task>, TaskError> {
    let content = fs::read_to_string(path).map_err(|_| TaskError::FileError)?;
    let mut ids = HashSet::new();
    content
        .lines()
        .map(|line| {
            let mut parts = line.split(";");
            let id: u32 = parts
                .next()
                .ok_or(TaskError::MissingColumn)?
                .parse()
                .map_err(|_| TaskError::ParseError)?;
            if ids.contains(&id) {
                return Err(TaskError::DuplicateIds);
            }
            ids.insert(id);
            let description = parts.next().ok_or(TaskError::MissingColumn)?;
            let priority: u8 = parts
                .next()
                .ok_or(TaskError::MissingColumn)?
                .parse()
                .map_err(|_| TaskError::ParseError)?;
            let status = match parts.next().ok_or(TaskError::MissingColumn)? {
                "Todo" => TaskStatus::Todo,
                "InProgress" => TaskStatus::InProgress,
                "Done" => TaskStatus::Done,
                _ => return Err(TaskError::InvalidStatus),
            };
            if let Some(depends) = parts.next() {
                let depends = depends
                    .split(',')
                    .map(|d| d.parse().map_err(|_| TaskError::ParseError))
                    .collect::<Result<Vec<u32>, TaskError>>()?;
                let mut task = Task::new_with_deps(id, description.to_string(), priority, &depends);
                task.set_status(status);
                return Ok(task);
            }
            let mut task = Task::new(id, description.to_string(), priority);
            task.set_status(status);
            Ok(task)
        })
        .collect()
}

pub fn count_done_tasks(tasks: &[Task]) -> usize {
    // VARIANTE 1:
    let mut count = 0;
    for task in tasks {
        if task.status == TaskStatus::Done {
            count += 1;
        }
    }
    count
    // VARIANTE 2:
    // tasks.iter().filter(|task| task.status == TaskStatus::Done).count()
}

pub fn check_circular_deps(tasks: &[Task]) -> Option<(u32, u32)> {
    // check for circular deps e.g. task 1 -> 2 -> 3 -> 1
    // returns a tupel that caused the cycle, not the whole path (3,1) in this case
    for task in tasks {
        let res = do_check_circular_deps(task, tasks, &mut vec![task.id]);
        if res.is_some() {
            return res;
        }
    }
    None
}

fn do_check_circular_deps(task: &Task, tasks: &[Task], seen: &mut Vec<u32>) -> Option<(u32, u32)> {
    for dep in &task.depends {
        if seen.contains(dep) {
            return Some((*dep, *seen.get(0)?));
        }
        seen.push(*dep);
        let res = do_check_circular_deps(get_task_by_id(tasks, *dep)?, tasks, seen);
        if res.is_some() {
            return res;
        }
        seen.pop()?;
    }
    None
}

fn get_task_by_id(tasks: &[Task], id: u32) -> Option<&Task> {
    // VARIANTE 1:
    for task in tasks {
        if task.id == id {
            return Some(task);
        }
    }
    None
    // VARIANTE 2:
    // tasks.iter().find(|task| task.id == id)
}

fn main() {
    println!("Implement the missing parts as described above.");
}
