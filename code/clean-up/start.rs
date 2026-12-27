pub fn longest(lengths: &[u32]) -> u32 {
  assert!(!lengths.is_empty(),"there has to be at least one hike");
  let mut longest=lengths[0];
  for i in 0..lengths.len() {
    if lengths[i]>longest { longest=lengths[i]; }
  }
  return longest;
}

pub fn report(names: &Vec<String>, lengths: &[u32]) -> String {
    if names.len()==0 { return String::from("no hikes"); }
    let mut report=String::new();
    for i in 0..names.len() {
        report.push_str(&format!("{}: {} m\n",names[i],lengths[i]));
    }
    return report;
}

pub fn walking_time(metres: u32) -> u32 {
    let mut walked=0; let mut time=0;
    while walked<metres {
          walked+=1000;
          time+=15;
    }
    return time;
}
