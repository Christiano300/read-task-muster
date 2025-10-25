## Tasks
yes - again. Tasks :)

We read csv files containing tasks in the following format:
(dt1,dt2) means dependent task1, dependent task2
````
id;description;priority;status;dt1,dt2
````
example:
````
1;Do laundry;3;Todo (no dependencies)
2;Do laundry;3;Todo;1 (dependent on 1)
2;Do laundry;3;InProgress;1,2 (dependent on 1 and 2)
````

### What is your Job now? Implement the functionality to
- Read Tasks from a file and return a Vector of Tasks
- Check how many Tasks are done
- Check if the Tasks have circular dependencies

### What will you need to do:
- define the Enums (error and task stati)
- for task stati implement the Display trait (see code)
- fill out all todos
- start with the reading and parsing (a bit of code is provided), Strings have a parse method. 
- implement the count done
- tackle the cycle check


## Hints

### Reading, parsing, mapping
For those of you, who are annoyed with for loops, use iterators and closures, syntax is like this
important hint: &x here destructures the reference i.e. it matches the reference which I get from iter
and provides direct access - i.e. it is the same as ``|x| *x ``
````rust
let numbers = vec![1, 2, 3, 4, 5];

// Closure that filters (&i32 explicitly to make a point)
let evens: Vec<&i32> = numbers.iter()
                        .filter(|&x| x % 2 == 0)
                        .collect(); 

// Closure that maps
let lens: Vec<_> = strings.iter()
                        .map(|&x| x.len())
                        .collect();

// less ideomatic
    // Closure checks if the number is even
let evens: Vec<&i32> = numbers.iter()
                        .filter(|x| *x % 2 == 0)
                        .collect(); 


let strings = vec!["foo","bar"];
// Closure map, type is important
let lens: Vec<i32> = strings.iter()
                        .map(|x| (*x).len())
                        .collect();
````

Make sure you provide the type you want on the left hand side e.g.
````rust
// will pass up ParseError - the ? operator!
let as_u32: u32  = "someNumberAsString"
    .parse().map_err(|_| TaskError::ParseError)?;
// as_u32 will be 42
let as_u32: u32  = "42".parse().map_err(|_| TaskError::ParseError)?;
````
### Additional Idas
As an exercise you might want to find the priority of a Task 
taking it's dependentds into account. I.e. a task's priority
might be the same as the priority of the task that depends on it
(we know that from CABS - Priortiy inheritence vs Priority inversion)


### Cycle detection
Perform a DFS in the graph of tasks. Yes it is a DA and we make sure it is a DAG. (<3 DOEL)
Keep track of tasks on the current exploration path (seen).

For each dependency:
- If we visit a task already on the path, cycle found!
- Otherwise, recursively check its dependencies.
- If we finish without finding a cycle: no circular dependency.

Pseudocode (do it differently if you want!), we don't return true
but the last Tupel.
````
fn check_circles(all_tasks):
    for each task in all_tasks:
        if explore(task, [], all_tasks):
            return true
    return false

fn explore(task, path, all_tasks):
    add task.id to path
    for each dep in task.depends:
        if dep in path:
            print("Cycle found between", task.id, "and", dep)
            return true
        depTask = find task in all_tasks with id = dep
        if explore(depTask, path, all_tasks):
            return true
    remove task.id from path
    return false
````
