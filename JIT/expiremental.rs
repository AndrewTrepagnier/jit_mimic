use std::fmt;

// ===========================================================================

#[derive(Debug, Clone)]
enum PyValue {
    Int(i64),
    String(String),
    Float(f64),      
    Unknown,
}

// This simulates how Python's xrange could receive ANY type of arguments
#[derive(Debug, Clone)]
struct Py2_xrange {
    start_arg: PyValue,   // Could be int, string, or anything. The datatype is unknown to python at this moment in the simulation
    stop_arg: PyValue,    
    step_arg: PyValue,    
    
    // After validation, we extract the actual integers
    start: Option<i64>,
    stop: Option<i64>,
    step: Option<i64>,
    current: i64,
}


impl Py2_xrange {

    fn new(start_arg: PyValue, stop_arg: PyValue, step_arg: PyValue) -> Self {
        Py2_xrange {
            start_arg,
            stop_arg,
            step_arg,
            start: None,
            stop: None,
            step: None,
            current: 0,
        }
    }
    
    // This simulates pythons immediate type checking of xrange arguments, example: xrange("hello", 5, 71) Raises TypeError
    fn py_validate_args(&mut self) -> Result<(), String> {

        // Check start kwarg
        match &self.start_arg {
            PyValue::Int(val) => self.start = Some(*val),
            _ => return Err(format!("TypeError: integer expected for start kwarg, got {:?}", self.start_arg)),
        }
        
        // Check stop kwarg
        match &self.stop_arg {
            PyValue::Int(val) => self.stop = Some(*val),
            _ => return Err(format!("TypeError: integer expected for stop kwarg, got {:?}", self.stop_arg)),
        }
        
        // Check step kwarg
        match &self.step_arg {
            PyValue::Int(val) => self.step = Some(*val),
            _ => return Err(format!("TypeError: integer expected for step kwarg, got {:?}", self.step_arg)),
        }
        
        self.current = self.start.unwrap();
        
        Ok(())
    }
    
    // Get next value (only works if validated)
    fn next(&mut self) -> Option<PyValue> {
        let start = self.start?;
        let stop = self.stop?;
        let step = self.step?;
        
        if (step > 0 && self.current >= stop) ||
           (step < 0 && self.current <= stop) {
            return None;
        }
        
        let value = self.current;
        self.current += step;
        Some(PyValue::Int(value))
    }
}

// ============================================================================
// The JIT's Profiling System
// ============================================================================

struct monitor {
    iter_counter: usize,
    type_guard: bool,                    // true if xrange args are valid integers
    consistent_datatypes_guard: bool,    // true if all iteration values are integers
    validation_errors: Vec<String>,      // Track what went wrong
}

impl monitor {
    fn new() -> Self {
        monitor {
            iter_counter: 0,
            type_guard: true,
            consistent_datatypes_guard: true,
            validation_errors: Vec::new(),
        }
    }
    
    // JIT check if xrange arguments are what we expect them to be 
    fn JITcheck_xrange_args(&mut self, xrange: &Py2_xrange) -> bool {
        println!("Checking xrange arguments...");
        
        // Check if start is an integer
        let start_ok = match &xrange.start_arg {
            PyValue::Int(val) => {
                println!("start: {} (integer)", val);
                true
            }
            other => {
                let msg = format!("start is {:?}, expected integer", other);
                println!("{}", msg);
                self.validation_errors.push(msg);
                false
            }
        };
        
        // Check if stop is an integer
        let stop_ok = match &xrange.stop_arg {
            PyValue::Int(val) => {
                println!("stop: {} (integer)", val);
                true
            }
            other => {
                let msg = format!("stop is {:?}, expected integer", other);
                println!("{}", msg);
                self.validation_errors.push(msg);
                false
            }
        };
        
        // Check if step is an integer
        let step_ok = match &xrange.step_arg {
            PyValue::Int(val) => {
                println!("step: {} (integer)", val);
                true
            }
            other => {
                let msg = format!("step is {:?}, expected integer", other);
                println!("{}", msg);
                self.validation_errors.push(msg);
                false
            }
        };


        
    
        self.type_guard = start_ok && stop_ok && step_ok;
        
        if self.type_guard {

            println!("All xrange arguments are valid!");

        } else {

            println!("Invalid xrange arguments detected!");

        }
        
        self.type_guard
    }
    



    // Record an iteration and check if the value type is consistent
    fn record_iteration(&mut self, value: &PyValue) {
        self.iter_counter += 1;
        
        // Check what type we got
        match value {
            PyValue::Int(_) => {
                // Good
            }
            other => {
                // Raise Flag, Not an integer
                self.consistent_datatypes_guard = false;

                let msg = format!("Iteration {} returned {:?}, expected Int", 
                                 self.iter_counter, other);

                self.validation_errors.push(msg);
            }
        }
    }
    