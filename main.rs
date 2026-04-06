use colored::*;
use sysinfo::{
    Components, CpuRefreshKind, Disks, Networks, RefreshKind, System,
};
use std::fs;
use std::time::Duration;

fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    let units = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < units.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    format!("{:.2} {}", size, units[unit_index])
}

fn format_duration(duration: Duration) -> String {
    let total_secs = duration.as_secs();
    let days = total_secs / 86400;
    let hours = (total_secs % 86400) / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;

    if days > 0 {
        format!("{}d {}h {}m {}s", days, hours, minutes, seconds)
    } else if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, seconds)
    } else {
        format!("{}m {}s", minutes, seconds)
    }
}

fn print_header() {
    println!("{}", "╔══════════════════════════════════════════════════════════╗".bright_cyan());
    println!("{}", "║              SYSTEM INFORMATION UTILITY                  ║".bright_cyan());
    println!("{}", "║                    v0.1.0 - sysinfo                      ║".bright_cyan());
    println!("{}", "╚══════════════════════════════════════════════════════════╝".bright_cyan());
    println!();
}

fn print_section_header(title: &str) {
    println!("{}", format!("─── {} ───", title).bright_yellow().bold());
}

fn print_info(label: &str, value: String) {
    println!("  {:<20} {}", format!("{}:", label.bold()), value);
}

fn get_cpu_info(sys: &System) -> Vec<String> {
    let mut info = Vec::new();
    let cpu_count = sys.cpus().len();
    if cpu_count > 0 {
        let cpu = &sys.cpus()[0];
        info.push(format!("{} x{}", cpu.brand(), cpu_count));
        info.push(format!("{:.2} GHz", cpu.frequency() as f64 / 1000.0));
    } else {
        info.push("Недоступно".to_string());
    }
    info
}

fn get_memory_info(sys: &System) -> (String, String, String) {
    let total = sys.total_memory();
    let available = sys.available_memory();
    let used = total - available;
    let percent = if total > 0 {
        (used as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    (
        format_bytes(total),
        format_bytes(used),
        format!("{:.1}%", percent),
    )
}

fn get_os_info() -> (String, String) {
    let os_name = System::name().unwrap_or_else(|| "Unknown".to_string());
    let os_version = System::os_version().unwrap_or_else(|| "Unknown".to_string());
    let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());
    (format!("{} {}", os_name, os_version), kernel)
}

fn get_uptime() -> String {
    if let Ok(uptime) = fs::read_to_string("/proc/uptime") {
        if let Some(secs_str) = uptime.split_whitespace().next() {
            if let Ok(secs) = secs_str.parse::<f64>() {
                return format_duration(Duration::from_secs(secs as u64));
            }
        }
    }
    "Недоступно".to_string()
}

fn main() {
    print_header();

    let mut sys = System::new_with_specifics(
        RefreshKind::nothing()
            .with_memory()
            .with_cpu(CpuRefreshKind::everything()),
    );

    sys.refresh_cpu();
    sys.refresh_memory();

    // OS Information
    print_section_header("ОПЕРАЦИОННАЯ СИСТЕМА");
    let (os_name, kernel) = get_os_info();
    print_info("ОС", os_name);
    print_info("Ядро", kernel);
    print_info("Uptime", get_uptime());
    println!();

    // CPU Information
    print_section_header("ПРОЦЕССОР");
    let cpu_info = get_cpu_info(&sys);
    print_info("Модель", cpu_info[0].clone());
    if cpu_info.len() > 1 {
        print_info("Частота", cpu_info[1].clone());
    }

    let cpu_usage = sys.global_cpu_usage();
    print_info("Загрузка", format!("{:.1}%", cpu_usage));
    println!();

    // Memory Information
    print_section_header("ПАМЯТЬ");
    let (total, used, percent) = get_memory_info(&sys);
    print_info("Всего", total);
    print_info("Используется", format!("{} ({})", used, percent));
    println!();

    // Disk Information
    print_section_header("ДИСКИ");
    let disks = Disks::new_with_refreshed_list();
    for (i, disk) in disks.iter().enumerate() {
        let name = disk.name().to_string_lossy();
        let mount_point = disk.mount_point().to_string_lossy();
        let total_space = disk.total_space();
        let available_space = disk.available_space();
        let used_space = total_space - available_space;
        let usage_percent = if total_space > 0 {
            (used_space as f64 / total_space as f64) * 100.0
        } else {
            0.0
        };

        if total_space > 0 {
            print_info(
                &format!("Диск {}", i + 1),
                format!(
                    "{} ({} / {})",
                    name,
                    format_bytes(used_space),
                    format_bytes(total_space)
                ),
            );
            print_info("Точка монтирования", mount_point.to_string());
            print_info("Файловая система", format!("{:.1}% использовано", usage_percent));
            println!();
        }
    }

    // Network Information
    print_section_header("СЕТЕВЫЕ ИНТЕРФЕЙСЫ");
    let networks = Networks::new_with_refreshed_list();
    for (name, data) in &networks {
        let received = data.received();
        let transmitted = data.transmitted();
        if received > 0 || transmitted > 0 {
            print_info(
                name,
                format!(
                    "↓ {}  ↑ {}",
                    format_bytes(received),
                    format_bytes(transmitted)
                ),
            );
        }
    }
    println!();

    // Process Count
    print_section_header("ПРОЦЕССЫ");
    let process_count = sys.processes().len();
    print_info("Активных процессов", process_count.to_string());
    println!();

    println!("{}", "──────────────────────────────────────────────────────────".bright_black());
    println!("{}", "Создано с помощью Rust | sysinfo-util v0.1.0".bright_black());
}
