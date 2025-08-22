#[doc = r"Register block"]
#[repr(C)]
pub struct RegisterBlock {
    _reserved0: [u8; 0x28],
    #[doc = "0x28 - SPITXFIFOCR is the SPI TX FIFO control register."]
    pub spitxfifocr: crate::Reg<spitxfifocr::SPITXFIFOCR_SPEC>,
    _reserved1: [u8; 0x02],
    #[doc = "0x2c - SPIRXFIFOCR is the SPI RX FIFO control register."]
    pub spirxfifocr: crate::Reg<spirxfifocr::SPIRXFIFOCR_SPEC>,
}
#[doc = "SPITXFIFOCR register accessor: an alias for `Reg<SPITXFIFOCR_SPEC>`"]
pub type SPITXFIFOCR = crate::Reg<spitxfifocr::SPITXFIFOCR_SPEC>;
#[doc = "SPITXFIFOCR is the SPI TX FIFO control register."]
pub mod spitxfifocr;
#[doc = "SPIRXFIFOCR register accessor: an alias for `Reg<SPIRXFIFOCR_SPEC>`"]
pub type SPIRXFIFOCR = crate::Reg<spirxfifocr::SPIRXFIFOCR_SPEC>;
#[doc = "SPIRXFIFOCR is the SPI RX FIFO control register."]
pub mod spirxfifocr;
