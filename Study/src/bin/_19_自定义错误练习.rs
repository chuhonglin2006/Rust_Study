// ============================================================
// 第 19 课（练习）：自定义错误 —— 成绩检查
// ============================================================
// 练习目标：定义一个带数据的错误枚举，实现 Display，并在函数中返回 Result

use std::fmt;

// 自定义错误：带上"出错的分数"和"合法范围"，信息更完整
#[derive(Debug)] // 必须有 Debug，才能 {:?} 打印
enum ScoreError {
    TooSmall { score: i32, min: i32, max: i32 },
    TooLarge { score: i32, min: i32, max: i32 },
}

// 实现 Display：{} 打印时显示的友好文字
impl fmt::Display for ScoreError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ScoreError::TooSmall { score, min, max } => {
                write!(f, "{score}太小了,范围应该在{min}~{max}之间")
            }
            ScoreError::TooLarge { score, min, max } => {
                write!(f, "{score}太大了,范围应该在{min}~{max}之间")
            }
        }
    }
}
// 如果想和其他错误一起使用 Box<dyn Error>，还需要补上：
// impl std::error::Error for ScoreError {}

// 检查分数是否在 0~100：合法返回 Ok(分数)，不合法返回对应的错误
fn check_score(score: i32) -> Result<i32, ScoreError> {
    if score < 0 {
        // 字段名和变量名相同时可以简写：score 等价于 score: score
        Err(ScoreError::TooSmall {
            score,
            min: 0,
            max: 100,
        })
    } else if score > 100 {
        Err(ScoreError::TooLarge {
            score,
            min: 0,
            max: 100,
        })
    } else {
        Ok(score)
    }
}

fn main() {
    match check_score(100) {
        Ok(score) => println!("{score}"), // 100（边界值，合法）
        Err(err) => println!("{err}"),
    }

    match check_score(101) {
        Ok(score) => println!("{score}"),
        Err(err) => println!("{err}"), // 101太大了,范围应该在0~100之间
    }

    match check_score(-1) {
        Ok(score) => println!("{score}"),
        Err(err) => println!("{err}"), // -1太小了,范围应该在0~100之间
    }
}
