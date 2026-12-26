use std::collections::{HashMap, HashSet};

use super::{Student, StudentListParseResult};

fn normalized_text(students: &[Student]) -> String {
    students
        .iter()
        .map(|student| student.name.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn parse_student_list_text_impl(
    raw_text: &str,
    existing_students: &[Student],
) -> StudentListParseResult {
    let mut existing_map = HashMap::with_capacity(existing_students.len());
    for student in existing_students {
        let name = student.name.trim();
        if !name.is_empty() {
            existing_map.insert(name.to_string(), student.clone());
        }
    }

    let mut seen = HashSet::new();
    let mut student_list = Vec::new();

    for name in raw_text
        .split(['\n', '\r', ',', '，'])
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        if seen.insert(name.to_string()) {
            if let Some(existing) = existing_map.get(name) {
                let weight = if existing.weight.is_finite() {
                    existing.weight
                } else {
                    1.0
                };
                student_list.push(Student {
                    name: name.to_string(),
                    weight,
                    avatar: existing.avatar.clone(),
                    academy: existing.academy.clone(),
                    club: existing.club.clone(),
                });
            } else {
                student_list.push(Student {
                    name: name.to_string(),
                    weight: 1.0,
                    avatar: None,
                    academy: None,
                    club: None,
                });
            }
        }
    }

    StudentListParseResult {
        normalized_text: normalized_text(&student_list),
        student_list,
    }
}

pub(crate) fn parse_student_list_csv_impl(
    raw_text: &str,
    existing_students: &[Student],
) -> StudentListParseResult {
    let mut existing_map = HashMap::with_capacity(existing_students.len());
    for student in existing_students {
        let name = student.name.trim();
        if !name.is_empty() {
            existing_map.insert(name.to_string(), student.clone());
        }
    }

    let mut seen = HashSet::new();
    let mut student_list = Vec::new();

    for (line_index, line) in raw_text.lines().enumerate() {
        let parts = line
            .split([',', '，', '\t'])
            .map(str::trim)
            .collect::<Vec<_>>();
        let Some(name) = parts.first().copied().filter(|name| !name.is_empty()) else {
            continue;
        };
        if line_index == 0 && matches!(name.to_ascii_lowercase().as_str(), "name" | "student") {
            continue;
        }
        if line_index == 0 && matches!(name, "姓名" | "名字") {
            continue;
        }
        if !seen.insert(name.to_string()) {
            continue;
        }

        let existing = existing_map.get(name);
        let weight = existing
            .map(|student| student.weight)
            .filter(|weight| weight.is_finite())
            .map(|weight| weight.max(0.0))
            .unwrap_or(1.0);
        let csv_academy = parts.get(1).copied().filter(|value| !value.is_empty());
        let csv_club = parts.get(2).copied().filter(|value| !value.is_empty());
        student_list.push(Student {
            name: name.to_string(),
            weight,
            avatar: existing.and_then(|student| student.avatar.clone()),
            academy: csv_academy
                .map(str::to_string)
                .or_else(|| existing.and_then(|student| student.academy.clone())),
            club: csv_club
                .map(str::to_string)
                .or_else(|| existing.and_then(|student| student.club.clone())),
        });
    }

    StudentListParseResult {
        normalized_text: normalized_text(&student_list),
        student_list,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_student_list_text_dedupes_and_preserves_weights() {
        let existing_students = vec![
            Student {
                name: "Alice".to_string(),
                weight: 1.7,
                avatar: Some("/img/alice.png".to_string()),
                academy: Some("Abydos".to_string()),
                club: None,
            },
            Student {
                name: "Bob".to_string(),
                weight: 0.4,
                avatar: None,
                academy: None,
                club: None,
            },
        ];

        let result = parse_student_list_text_impl(
            " Alice\r\nBob, Charlie，Delta\nAlice\n\n",
            &existing_students,
        );

        assert_eq!(result.normalized_text, "Alice\nBob\nCharlie\nDelta");
        assert_eq!(result.student_list.len(), 4);
        assert_eq!(result.student_list[0].name, "Alice");
        assert_eq!(result.student_list[0].weight, 1.7);
        assert_eq!(result.student_list[1].name, "Bob");
        assert_eq!(result.student_list[1].weight, 0.4);
        assert_eq!(result.student_list[2].name, "Charlie");
        assert_eq!(result.student_list[2].weight, 1.0);
    }

    #[test]
    fn parse_student_list_csv_reads_columns_and_preserves_existing_weight() {
        let existing_students = vec![Student {
            name: "白子".to_string(),
            weight: 1.8,
            avatar: Some("/img/shiroko.png".to_string()),
            academy: Some("旧学院".to_string()),
            club: None,
        }];

        let result = parse_student_list_csv_impl(
            "姓名,学院,社团\n白子,阿比多斯,对策委员会\n阿罗娜,夏莱,学生会\n白子,重复,重复\n",
            &existing_students,
        );

        assert_eq!(result.student_list.len(), 2);
        assert_eq!(result.normalized_text, "白子\n阿罗娜");
        assert_eq!(result.student_list[0].weight, 1.8);
        assert_eq!(
            result.student_list[0].avatar.as_deref(),
            Some("/img/shiroko.png")
        );
        assert_eq!(result.student_list[0].academy.as_deref(), Some("阿比多斯"));
        assert_eq!(result.student_list[0].club.as_deref(), Some("对策委员会"));
        assert_eq!(result.student_list[1].academy.as_deref(), Some("夏莱"));
    }
}
