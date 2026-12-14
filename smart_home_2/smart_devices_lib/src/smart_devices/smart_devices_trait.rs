pub trait ReportDevice {
    fn name(&self) -> &str;
    fn print_status(&self);
}
