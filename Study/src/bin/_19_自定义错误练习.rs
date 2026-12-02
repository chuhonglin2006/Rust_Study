use std::fmt;
// 自定义错误练习

#[derive(Debug)]
enum ScoreError {
    TooSmall {score:i32,min:i32,max:i32},
    TooLarge {score:i32,min:i32,max:i32}
}

impl fmt::Display for ScoreError {
    fn fmt(&self,f:&mut fmt::Formatter) ->fmt::Result {
        match self {
            ScoreError::TooSmall {score, min, max} => write!(f,"{score}太小了,范围应该在{min}~{max}之间"),
            ScoreError::TooLarge {score,min,max} => write!(f,"{score}太大了,范围应该在{min}~{max}之间")
        }
    }
}

fn check_score(score:i32) -> Result<i32,ScoreError> {
    if score < 0 {
        Err(ScoreError::TooSmall {score,min:0,max:100})
    } else if score > 100 {
        Err(ScoreError::TooLarge {score,min:0,max:100})
    } else {
        Ok(score)
    }
}

fn main() {
    match check_score(100) {
        Ok(score) => println!("{score}"),
        Err(err) => println!("{err}")
    }

    match check_score(101) {
        Ok(score) => println!("{score}"),
        Err(err) => println!("{err}")
    }

    match check_score(-1) {
        Ok(score) => println!("{score}"),
        Err(err) => println!("{err}")
    }
}