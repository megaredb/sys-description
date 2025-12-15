use raw_cpuid::CpuId;
use sysinfo::{Disks, System};

fn main() {
    let mut sys = System::new_all();
    sys.refresh_all();

    println!("==========================================");
    println!("   ЗВІТ ПРО СИСТЕМУ   ");
    println!("==========================================\n");

    println!("--- ЗАГАЛЬНА ІНФОРМАЦІЯ ---");
    println!(
        "Назва системи:    {:?}",
        System::name().unwrap_or("N/A".to_string())
    );
    println!(
        "Версія ядра:      {:?}",
        System::kernel_version().unwrap_or("N/A".to_string())
    );
    println!(
        "Версія OS:        {:?}",
        System::os_version().unwrap_or("N/A".to_string())
    );
    println!(
        "Ім'я хоста:       {:?}",
        System::host_name().unwrap_or("N/A".to_string())
    );
    println!();

    println!("--- ЦЕНТРАЛЬНИЙ ПРОЦЕСОР (через sysinfo) ---");
    let cpus = sys.cpus();
    if let Some(cpu) = cpus.first() {
        println!("Модель ЦП:        {}", cpu.brand());
        println!("Виробник:         {}", cpu.vendor_id());
        println!("Частота (поточна): {} МГц", cpu.frequency());
    }
    println!(
        "Кількість фізичних ядер: {}",
        System::physical_core_count().unwrap_or(0)
    );
    println!("Кількість логічних ядер: {}", cpus.len());

    println!("\n--- ДЕТАЛІ CPUID (Low-level) ---");
    let cpuid = CpuId::new();

    if let Some(info) = cpuid.get_vendor_info() {
        println!("Vendor ID (CPUID):  {}", info.as_str());
    }

    if let Some(caches) = cpuid.get_cache_parameters() {
        println!("Кеш-пам'ять:");
        for cache in caches {
            let size_kb = (cache.sets() as u64
                * cache.coherency_line_size() as u64
                * cache.physical_line_partitions() as u64
                * cache.associativity() as u64)
                / 1024;
            println!(
                "  L{} Cache: ~{} KB (Type: {:?})",
                cache.level(),
                size_kb,
                cache.cache_type()
            );
        }
    } else {
        println!("  Не вдалося отримати детальну інформацію про кеш через CPUID.");
    }
    println!();

    println!("--- ОПЕРАТИВНА ПАМ'ЯТЬ ---");
    let total_mem_gb = sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
    let used_mem_gb = sys.used_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
    println!("Всього пам'яті:   {total_mem_gb:.2} ГБ");
    println!("Використано:      {used_mem_gb:.2} ГБ");
    println!(
        "Вільно:           {:.2} ГБ",
        (sys.total_memory() - sys.used_memory()) as f64 / 1024.0 / 1024.0 / 1024.0
    );
    println!();

    println!("--- НАКОПИЧУВАЧІ ---");
    for disk in Disks::new_with_refreshed_list().list() {
        let disk_total_gb = disk.total_space() as f64 / 1024.0 / 1024.0 / 1024.0;
        println!("Диск: {:?}", disk.name());
        println!("  Тип:        {:?}", disk.kind());
        println!("  Файлова система: {:?}", disk.file_system());
        println!("  Точка монтування: {:?}", disk.mount_point());
        println!("  Обсяг:      {disk_total_gb:.2} ГБ");
    }
}
