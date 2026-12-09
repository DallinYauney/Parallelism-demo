// mod boilerplate;

use std::{
    collections::HashMap,
    simd::u16x32,
    time::{SystemTime, UNIX_EPOCH},
};

#[allow(dead_code)]
pub type VecType = u16x32;
pub type Func<'a> = &'a dyn Fn(u16);

pub struct Strategy<'a> {
    function: Func<'a>,
    name: &'a str,
    result: Option<u128>,
}

impl<'a> Strategy<'a> {
    pub fn new_into(dict: &mut HashMap<&'a str, Self>, name: &'a str, func: Func<'a>) {
        let output = Strategy {
            function: func,
            name: name,
            result: None,
        };

        dict.insert(name, output);
    }

    pub fn update(&mut self, count: u16) {
        let time = timeit(count, self.function);
        self.result = Some(time);
    }

    pub fn time(&self) -> u128 {
        match self.result {
            Some(length) => length,
            None => 0,
        }
    }

    pub fn print(&self) {
        println!("{}", self);
    }
}

impl std::fmt::Display for Strategy<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} microseconds", self.name, self.time())
    }
}

pub fn timeit(num: u16, func: &dyn Fn(u16)) -> u128 {
    let start = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_micros();

    func(num);

    let end = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_micros();

    return end - start;
}

pub fn clear_screen() {
    print!("{esc}[2J{esc}[1;1H", esc = 27 as char);
}
