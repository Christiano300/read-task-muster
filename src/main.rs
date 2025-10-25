use std::collections::HashSet;
use std::fmt::Display;
use std::fs;
use std::num::ParseIntError;

#[cfg(test)]
mod tests;

#[derive(Debug, PartialEq, Eq)]
pub enum TaskStatus {
    // FIXME
}

#[derive(Debug)]
pub enum TaskError {
    //FIXME
    ParseError
}

#[derive(Debug)]
pub struct Task {
    // define
}

impl Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let txt = "fixme";
        // translate the defined Task stati to string here
        todo!();
        f.write_str(txt)  // this is neede for println{"{}", TaskStatus}
    }
}

impl Task {
    pub fn new(id: u32, description: String, priority: u8) -> Self {
        // create a new task (no deps)
        todo!()
    }

    pub fn new_with_deps(id: u32, description: String, priority: u8, depends: &[u32]) -> Self {
        // create a new task with deps
        todo!()
    }

    pub fn set_status(&mut self, new_status: TaskStatus) {
        // change the status
        todo!()
    }

    pub fn display(&self) -> String {
        // for testing - provide a string represnetation of your task
        todo!()
    }
}

pub fn load_tasks_from_file(path: &str) -> Result<Vec<Task>, TaskError> {
    // read the lines - handle the error (.map_err(|val| expression) might come in handy)
    let content = fs::read_to_string(path);
    // handle each line and value - this might be helpful
    let as_u32: u32  = "someNumberAsString".parse().map_err(|_| TaskError::ParseError)?;
    // handle dups i.e. no tasks with same id

    todo!()
}


pub fn count_done_tasks(tasks: &[Task]) -> usize {
   // count the tasks in stat done
   todo!()
}


pub fn check_circular_deps(tasks: &[Task]) -> Option<(u32, u32)> {
    // check for circular deps e.g. task 1 -> 2 -> 3 -> 1
    // returns a tupel that caused the cycle, not the whole path (3,1) in this case
    todo!()
}

fn do_check_circular_deps(task: &Task, tasks: &[Task], seen: &mut Vec<u32>) -> Option<(u32, u32)> {
    // this might or might not be helpful, delete if you do it differently
    todo!()
}


fn get_task_by_id(tasks: &[Task],id: u32) -> Option<&Task>{
      // this might or might not be helpful, delete if you do it differently
    todo!()
}


fn main() {
    println!("Implement the missing parts as described above.");
}
