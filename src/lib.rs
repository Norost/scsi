//!
//! [SCSI Documentation](https://www.seagate.com/files/staticfiles/support/docs/manual/Interface%20manuals/100293068j.pdf)

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

use core::fmt;
use private::Sealed;

pub trait Command: Sealed {
    fn into_raw(self, buf: &mut [u8]) -> &[u8];
}

macro_rules! cmd {
    { [$struct:ident $op:literal] $($field:ident: $ty:ty),* $(,)? } => {
        #[repr(C)]
        pub struct $struct {
            $(pub $field: $ty,)*
        }

        impl Sealed for $struct {}

        impl Command for $struct {
            fn into_raw(self, buf: &mut [u8]) -> &[u8] {
                buf[0] = $op;
                let mut b = &mut buf[1..];
                $({
                    let (x, y);
                    x = self.$field.to_be_bytes();
                    (y, b) = b.split_at_mut(x.len());
                    y.copy_from_slice(&x);
                })*
                let l = b.len();
                &buf[..buf.len() - l]
            }
        }
    };
}

cmd! {
    [Inquiry 0x12]
    evpd: u8,
    page_code: u8,
    allocation_length: u16,
    control: u8,
}

pub struct InquiryData {
    pub peripheral_device_type: u8,
    pub peripheral_qualifier: u8,
    pub rmb: bool,
    pub version: u8,
    pub response_data_format: u8,
    pub hisup: bool,
    pub normaca: bool,
    pub additional_length: u8,
    pub protect: bool,
    pub three_pc: bool,
    pub tpgs: u8,
    pub acc: bool,
    pub sccs: bool,
    pub multip: bool,
    pub vs_1: bool,
    pub encserv: bool,
    pub vs_2: bool,
    pub cmdque: bool,
    pub t10_vendor_identification: [u8; 8],
    pub product_identification: [u8; 16],
    pub product_revision_level: [u8; 4],
}

impl TryFrom<&[u8]> for InquiryData {
    type Error = InvalidInquiryData;

    fn try_from(a: &[u8]) -> Result<Self, Self::Error> {
        if a.len() < 36 {
            return Err(InvalidInquiryData::InvalidLength);
        }
        let s = Self {
            peripheral_device_type: a[0] & 0x1f,
            peripheral_qualifier: a[0] >> 5,
            rmb: a[1] & 0x80 != 0,
            version: a[2],
            response_data_format: a[3] & 0xf,
            hisup: a[3] & 0x10 != 0,
            normaca: a[3] & 0x20 != 0,
            additional_length: a[4],
            protect: a[5] & 0x1 != 0,
            three_pc: a[5] & 0x8 != 0,
            tpgs: a[5] >> 4 & 0x3,
            acc: a[5] & 0x40 != 0,
            sccs: a[5] & 0x80 != 0,
            multip: a[6] & 0x10 != 0,
            vs_1: a[6] & 0x20 != 0,
            encserv: a[6] & 0x40 != 0,
            vs_2: a[7] & 0x1 != 0,
            cmdque: a[7] & 0x2 != 0,
            t10_vendor_identification: a[8..=15].try_into().unwrap(),
            product_identification: a[16..=31].try_into().unwrap(),
            product_revision_level: a[32..=35].try_into().unwrap(),
        };
        // TODO additional data
        Ok(s)
    }
}

impl fmt::Debug for InquiryData {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut f = f.debug_struct(stringify!(InquiryData));
        macro_rules! m {
            ($s:ident $f:ident $($n:ident)*) => {
                $(f.field(stringify!($n), &$s.$n);)*
            };
        }
        m!(self f peripheral_device_type peripheral_qualifier rmb version response_data_format
            hisup normaca additional_length protect three_pc tpgs acc sccs multip vs_1 encserv
            vs_2 cmdque);
        let s = bstr::BStr::new;
        f.field("t10_vendor_identification", &s(&self.t10_vendor_identification[..]));
        f.field("product_identification", &s(&self.product_identification));
        f.field("product_revision_level", &s(&self.product_revision_level));
        f.finish()
    }
}

#[derive(Debug)]
pub enum InvalidInquiryData {
    InvalidLength,
}

cmd! {
    [ReadCapacity10 0x25]
    _reserved: u64,
    control: u8,
}

#[derive(Debug)]
pub struct ReadCapacity10Data {
    pub returned_logical_block_address: u32,
    pub block_length: u32,
}

impl From<[u8; 8]> for ReadCapacity10Data {
    fn from([a, b, c, d, e, f, g, h]: [u8; 8]) -> Self {
        Self {
            returned_logical_block_address: u32::from_be_bytes([a, b, c, d]),
            block_length: u32::from_be_bytes([e, f, g, h]),
        }
    }
}

cmd! {
    [Read10 0x28]
    flags: u8,
    address: u32,
    group_number: u8,
    length: u16,
    control: u8,
}

cmd! {
    [Write10 0x2a]
    flags: u8,
    address: u32,
    group_number: u8,
    length: u16,
    control: u8,
}

mod private {
    pub trait Sealed {}
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn read10() {
        let cmd = Read10 {
            flags: 12,
            address: 0xdeadbeef,
            group_number: 42,
            length: 0x1337,
            control: 21,
        };
        assert_eq!(
            cmd.into_raw(&mut [0; 32]),
            &[0x28, 12, 0xde, 0xad, 0xbe, 0xef, 42, 0x13, 0x37, 21]
        );
    }
}
