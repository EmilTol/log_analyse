use std::collections::HashMap;
use dialoguer::Select;
use dialoguer::Input;
use dialoguer::theme::ColorfulTheme;

use std::fs;

struct LogStats {
    total_lines: usize,
    info_lines: usize,
    warning_lines: usize,
    errors_lines: usize,
}

struct ErrorEntry {
    service: String,
    message: String,
    count: usize,
}

fn main() {
    loop {
        let menu_items = vec![
            "Analyser logfil",
            "Top fejl",
            "Afslut",
        ];

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Vælgt en handling")
            .items(&menu_items)
            .default(0)
            .interact()
            .unwrap();

        match selection {
            0 => {
                let filepath: String = Input::with_theme(&ColorfulTheme::default())
                    .with_prompt("Indtast filsti")
                    .interact()
                    .unwrap();

                match fs::read_to_string(&filepath) {
                    Ok(content) => {
                        let stats = analyse_log_file(&content);
                        print_stats(&stats);
                    }
                    Err(error) => {
                        println!("Fejl: {}", error);
                    }
                }
            }
            1 => {
                let filepath: String = Input::with_theme(&ColorfulTheme::default())
                    .with_prompt("Indtast filsti")
                    .interact()
                    .unwrap();

                match fs::read_to_string(&filepath) {
                    Ok(content) => {
                        let errors = find_most_frequent_errors(&content);
                        print_frequent_errors(&errors);
                    }
                    Err(error) => {
                        println!("Fejl: {}", error);
                    }
                }
            }
            _ => break,
        }
    }
}

fn analyse_log_file(content: &str) -> LogStats {
    let mut stats = LogStats {
        total_lines: 0,
        info_lines: 0,
        warning_lines: 0,
        errors_lines: 0,
    };

    for line in content.lines() {
        stats.total_lines += 1;

        if line.contains("INFO") {
            stats.info_lines += 1;
        } else if line.contains("WARNING") {
            stats.warning_lines += 1;
        } else if line.contains("ERROR") {
            stats.errors_lines += 1;
        }
    }

    stats
}

fn find_most_frequent_errors(content: &str) -> Vec<ErrorEntry> {
    // Opretter et HashMap til at tælle fejl. nøglen er (tjeneste, besked) og værdien er antallet
    let mut counts: HashMap<(String, String), usize> = HashMap::new();

    // Gå igennem hver linje i logfilen
    for line in content.lines() {
        // Spring linjer over der ikke er fejl (ERROR)
        if !line.contains("ERROR") {
            continue;
        }

        // Del linjen op ved mellemrum
        let parts: Vec<&str> = line.split_whitespace().collect();
        // Hvis linjen har færre end 5 dele springer vi den over
        if parts.len() < 5 {
            continue;
        }

        // Fjerde element (index 3) er tjenestenavnet, f.eks. "auth-service"
        let service = parts[3].to_string();

        // Tag ordene fra index 4 og frem, men stop når vi rammer et ord med "="
        // F.eks. "Invalid password user_id=42" → ["Invalid", "password"]
        let message_parts: Vec<&str> = parts[4..]
            .iter()
            .take_while(|part| !part.contains("="))
            .copied()
            .collect();

        // Saml ordene til en streng med mellemrum, f.eks. "Invalid password"
        let message = message_parts.join(" ");

        // Hvis beskeden er tom, spring over linjen
        if message.is_empty() {
            continue;
        }

        // Tæl denne (tjeneste, besked)-kombination — opret posten med 0 hvis den ikke findes, og læg 1 til
        *counts.entry((service, message)).or_default() += 1;
    }

    // Omdan oversigten til en liste af ErrorEntry-objekter
    let mut entries: Vec<ErrorEntry> = counts
        .into_iter()
        .map(|((service, message), count)| ErrorEntry {
            service,
            message,
            count,
        })
        .collect();

    // Sorter listen så de hyppigste fejl kommer først (størst antal først)
    entries.sort_by(|a, b| b.count.cmp(&a.count));
    // Behold kun de top 5 hyppigste fejl
    entries.truncate(5);
    entries
}


fn print_stats(stats: &LogStats) {
    println!();
    println!("Resultat af analysen");
    println!("--------------------");
    println!("Antal linjer: {}", stats.total_lines);
    println!("INFO: {}", stats.info_lines);
    println!("WARNING: {}", stats.warning_lines);
    println!("ERROR: {}", stats.errors_lines);
}

fn print_frequent_errors(errors: &[ErrorEntry]) {
    println!();
    println!("Hyppigste fejlbeskeder");
    println!("----------------------");

    if errors.is_empty() {
        println!("Ingen fejl fundet.");
        return;
    }

    for (i, entry) in errors.iter().enumerate() {
        println!(
            "{}. [{}] {} — {} forekomst(er)",
            i + 1,
            entry.service,
            entry.message,
            entry.count
        );
    }
}

