use std::{env, fs, thread, time::{Duration, SystemTime, UNIX_EPOCH}};

fn read(path: &str) -> String { fs::read_to_string(path).unwrap_or_default().trim().to_string() }

fn cpu_total_idle() -> Option<(u64,u64)> {
    let line=read("/proc/stat").lines().next()?.to_string();
    let mut n=line.split_whitespace().skip(1).filter_map(|v| v.parse::<u64>().ok());
    let user=n.next()?; let nice=n.next()?; let system=n.next()?; let idle=n.next()?;
    let iowait=n.next().unwrap_or(0); let irq=n.next().unwrap_or(0); let softirq=n.next().unwrap_or(0); let steal=n.next().unwrap_or(0);
    Some((user+nice+system+idle+iowait+irq+softirq+steal, idle+iowait))
}
fn mem_mb() -> (u64,u64) {
    let m=read("/proc/meminfo");
    let get=|key:&str| m.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1)).and_then(|v|v.parse::<u64>().ok()).unwrap_or(0)/1024;
    (get("MemTotal:"),get("MemAvailable:"))
}
fn thermal() -> Vec<(String,f64)> {
    let mut out=Vec::new();
    if let Ok(entries)=fs::read_dir("/sys/class/thermal") {
        for e in entries.flatten() {
            let p=e.path();
            if !p.file_name().unwrap_or_default().to_string_lossy().starts_with("thermal_zone") {continue;}
            let typ=fs::read_to_string(p.join("type")).unwrap_or_else(|_|"unknown".into()).trim().to_string();
            if let Ok(v)=fs::read_to_string(p.join("temp")).unwrap_or_default().trim().parse::<f64>() {
                out.push((typ,if v>1000.0 {v/1000.0} else {v}));
            }
        }
    }
    out
}
fn freq_mhz() -> String {
    read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq").parse::<u64>()
        .map(|v|format!("{:.0}",v as f64/1000.0)).unwrap_or_default()
}
fn governor() -> String { read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor") }
fn process_match(name:&str)->(String,String) {
    if name.is_empty(){return (String::new(),String::new());}
    let self_pid=std::process::id();
    if let Ok(entries)=fs::read_dir("/proc") {
        for e in entries.flatten() {
            if let Ok(pid)=e.file_name().to_string_lossy().parse::<u32>() {
                if pid==self_pid { continue; }
                let comm=read(&format!("/proc/{}/comm",pid));
                if comm.to_lowercase().contains(&name.to_lowercase()) {
                    let stat=read(&format!("/proc/{}/stat",pid));
                    let after=stat.rsplit_once(") ").map(|x|x.1).unwrap_or("");
                    let vals:Vec<&str>=after.split_whitespace().collect();
                    let rss=vals.get(21).and_then(|v|v.parse::<i64>().ok()).unwrap_or(0).max(0) as u64;
                    return (pid.to_string(),format!("{:.1}",(rss*4096) as f64/1048576.0));
                }
            }
        }
    }
    (String::new(),String::new())
}
fn main() {
    let args:Vec<String>=env::args().collect();
    let seconds=args.get(1).and_then(|v|v.parse::<u64>().ok()).unwrap_or(300).clamp(5,86400);
    let target=args.get(2).cloned().unwrap_or_else(||"re4".into());
    let out=args.get(3).cloned().unwrap_or_else(||"re4-perf.csv".into());
    let mut csv=String::from("unix_time,cpu_total_pct,mem_total_mb,mem_available_mb,cpu_mhz,governor,process_pid,process_rss_mb,thermal_zones_c\n");
    let mut prev=cpu_total_idle();
    for _ in 0..seconds {
        let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let cur=cpu_total_idle();
        let cpu=match (prev,cur) { (Some((pt,pi)),Some((ct,ci))) if ct>pt && ci>=pi => format!("{:.1}",100.0*((ct-pt)-(ci-pi)) as f64/(ct-pt) as f64), _=>String::new() };
        prev=cur;
        let (mt,ma)=mem_mb();
        let (pid,rss)=process_match(&target);
        let therm=thermal().iter().map(|(n,t)|format!("{}:{:.1}",n,t)).collect::<Vec<_>>().join("|");
        let clean=|s:String|s.replace(','," ").replace('\n'," ");
        csv.push_str(&format!("{},{},{},{},{},{},{},{},{}\n",now,cpu,mt,ma,freq_mhz(),clean(governor()),pid,rss,therm));
        thread::sleep(Duration::from_secs(1));
    }
    if let Err(e)=fs::write(&out,csv) { eprintln!("Falha ao salvar {}: {}",out,e); std::process::exit(2); }
    println!("Coleta concluída: {} segundos. CSV: {}",seconds,out);
}
