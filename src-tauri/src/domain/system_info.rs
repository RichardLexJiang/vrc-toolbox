#[derive(Debug)]
pub struct GpuStaticInfo {
    name: String,
    vendor_id: u32,
    device_id: u32,
    device_type: wgpu::DeviceType,
    backend: String,
    driver: String,
}

impl GpuStaticInfo {
    pub fn new(
        name: String,
        vendor_id: u32,
        device_id: u32,
        device_type: wgpu::DeviceType,
        backend: String,
        driver: String,
    ) -> Self {
        Self {
            name,
            vendor_id,
            device_id,
            device_type,
            backend,
            driver,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn vendor_id(&self) -> u32 {
        self.vendor_id
    }

    pub fn device_id(&self) -> u32 {
        self.device_id
    }

    pub fn device_type(&self) -> wgpu::DeviceType {
        self.device_type
    }

    pub fn backend(&self) -> &str {
        &self.backend
    }

    pub fn driver(&self) -> &str {
        &self.driver
    }
}
