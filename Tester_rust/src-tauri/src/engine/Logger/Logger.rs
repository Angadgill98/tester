

pub enum LoggerMode {
    ConsoleOnly,
    FileOnly,
    None,
    Both,
}

pub enum LoggerType {
    Console(ConsoleLogger),
    File(FileLogger),
    Both(BothLogger),
    None,
}

impl LoggerType{
    
}

pub struct LOGGER{
    mode:LoggerMode,
    logger:LoggerType
}

trait Logger{
    fn info(&self, message: &str);
    fn warn(&self, message: &str);
    fn error(&self, message: &str);
    fn flush(&self);
}

struct ConsoleLogger{
    
}

struct FileLogger{
    
}

struct BothLogger{
    console_logger:ConsoleLogger,
    file:FileLogger
}

