// === reject: swap does nothing if the first number is the smaller one
pub fn swap(a: &mut i32, b: &mut i32) {
    if *a > *b {
        std::mem::swap(a, b);
    }
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

// === reject: swap goes through f32, so large numbers lose their last digits
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a as f32;
    *a = *b;
    *b = old as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

// === reject: swap goes through i16 for the second number
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *b as i16;
    *b = *a;
    *a = old as i32;
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

// === reject: raise_all keeps the results between -1000 and 1000
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth = (*depth + by).clamp(-1000, 1000);
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

// === reject: raise_all never goes below zero
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        let raised = *depth + by;
        *depth = if raised < 0 && *depth >= 0 { 0 } else { raised };
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

// === reject: limit_all sorts the list
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    depths.sort();
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

// === reject: limit_all stops at the first number that is low enough
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth <= highest {
            break;
        }
        *depth = highest;
    }
}
