pub const DEFAULT_ADDRESS: u16 = 0x28;

pub const CHIP_ID: u8 = 0x00;
pub const PAGE_ID: u8 = 0x07;

pub const ACC_DATA_X_LSB: u8 = 0x08;
pub const GYR_DATA_X_LSB: u8 = 0x14;
pub const QUA_DATA_W_LSB: u8 = 0x20;
pub const LIA_DATA_X_LSB: u8 = 0x28;

pub const CALIB_STAT: u8 = 0x35;
pub const UNIT_SEL: u8 = 0x3B;
pub const OPR_MODE: u8 = 0x3D;
pub const PWR_MODE: u8 = 0x3E;

pub const CHIP_ID_VALUE: u8 = 0xA0;

pub const CONFIG_MODE: u8 = 0x00;
pub const NDOF_MODE: u8 = 0x0C;
pub const NORMAL_POWER: u8 = 0x00;

pub const DATA_START: u8 = ACC_DATA_X_LSB;
pub const DATA_LENGTH: usize = 38;
