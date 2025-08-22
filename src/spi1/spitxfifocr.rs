#[doc = "Register `SPITXFIFOCR` reader"]
pub struct R(crate::R<SPITXFIFOCR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<SPITXFIFOCR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<SPITXFIFOCR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<SPITXFIFOCR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `SPITXFIFOCR` writer"]
pub struct W(crate::W<SPITXFIFOCR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<SPITXFIFOCR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl core::ops::DerefMut for W {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl From<crate::W<SPITXFIFOCR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<SPITXFIFOCR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Threshold for triggering a TX FIFO interrupt.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum TXINTSIZE_A {
    #[doc = "0: 1."]
    THRESHOLD_1 = 0,
    #[doc = "1: 4."]
    THRESHOLD_4 = 1,
    #[doc = "2: 8."]
    THRESHOLD_8 = 2,
    #[doc = "3: 16."]
    THRESHOLD_16 = 3,
    #[doc = "4: 32."]
    THRESHOLD_32 = 4,
    #[doc = "5: 48."]
    THRESHOLD_48 = 5,
    #[doc = "6: 56."]
    THRESHOLD_56 = 6,
    #[doc = "7: 64."]
    THRESHOLD_64 = 7,
}
impl From<TXINTSIZE_A> for u8 {
    #[inline(always)]
    fn from(variant: TXINTSIZE_A) -> Self {
        variant as _
    }
}
#[doc = "Field `txintsize` reader - Threshold for triggering a TX FIFO interrupt."]
pub struct TXINTSIZE_R(crate::FieldReader<u8, TXINTSIZE_A>);
impl TXINTSIZE_R {
    pub(crate) fn new(bits: u8) -> Self {
        TXINTSIZE_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> TXINTSIZE_A {
        match self.bits {
            0 => TXINTSIZE_A::THRESHOLD_1,
            1 => TXINTSIZE_A::THRESHOLD_4,
            2 => TXINTSIZE_A::THRESHOLD_8,
            3 => TXINTSIZE_A::THRESHOLD_16,
            4 => TXINTSIZE_A::THRESHOLD_32,
            5 => TXINTSIZE_A::THRESHOLD_48,
            6 => TXINTSIZE_A::THRESHOLD_56,
            7 => TXINTSIZE_A::THRESHOLD_64,
            _ => unreachable!(),
        }
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_1`"]
    #[inline(always)]
    pub fn is_threshold_1(&self) -> bool {
        **self == TXINTSIZE_A::THRESHOLD_1
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_4`"]
    #[inline(always)]
    pub fn is_threshold_4(&self) -> bool {
        **self == TXINTSIZE_A::THRESHOLD_4
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_8`"]
    #[inline(always)]
    pub fn is_threshold_8(&self) -> bool {
        **self == TXINTSIZE_A::THRESHOLD_8
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_16`"]
    #[inline(always)]
    pub fn is_threshold_16(&self) -> bool {
        **self == TXINTSIZE_A::THRESHOLD_16
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_32`"]
    #[inline(always)]
    pub fn is_threshold_32(&self) -> bool {
        **self == TXINTSIZE_A::THRESHOLD_32
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_48`"]
    #[inline(always)]
    pub fn is_threshold_48(&self) -> bool {
        **self == TXINTSIZE_A::THRESHOLD_48
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_56`"]
    #[inline(always)]
    pub fn is_threshold_56(&self) -> bool {
        **self == TXINTSIZE_A::THRESHOLD_56
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_64`"]
    #[inline(always)]
    pub fn is_threshold_64(&self) -> bool {
        **self == TXINTSIZE_A::THRESHOLD_64
    }
}
impl core::ops::Deref for TXINTSIZE_R {
    type Target = crate::FieldReader<u8, TXINTSIZE_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `txintsize` writer - Threshold for triggering a TX FIFO interrupt."]
pub struct TXINTSIZE_W<'a> {
    w: &'a mut W,
}
impl<'a> TXINTSIZE_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: TXINTSIZE_A) -> &'a mut W {
        self.bits(variant.into())
    }
    #[doc = "1."]
    #[inline(always)]
    pub fn threshold_1(self) -> &'a mut W {
        self.variant(TXINTSIZE_A::THRESHOLD_1)
    }
    #[doc = "4."]
    #[inline(always)]
    pub fn threshold_4(self) -> &'a mut W {
        self.variant(TXINTSIZE_A::THRESHOLD_4)
    }
    #[doc = "8."]
    #[inline(always)]
    pub fn threshold_8(self) -> &'a mut W {
        self.variant(TXINTSIZE_A::THRESHOLD_8)
    }
    #[doc = "16."]
    #[inline(always)]
    pub fn threshold_16(self) -> &'a mut W {
        self.variant(TXINTSIZE_A::THRESHOLD_16)
    }
    #[doc = "32."]
    #[inline(always)]
    pub fn threshold_32(self) -> &'a mut W {
        self.variant(TXINTSIZE_A::THRESHOLD_32)
    }
    #[doc = "48."]
    #[inline(always)]
    pub fn threshold_48(self) -> &'a mut W {
        self.variant(TXINTSIZE_A::THRESHOLD_48)
    }
    #[doc = "56."]
    #[inline(always)]
    pub fn threshold_56(self) -> &'a mut W {
        self.variant(TXINTSIZE_A::THRESHOLD_56)
    }
    #[doc = "64."]
    #[inline(always)]
    pub fn threshold_64(self) -> &'a mut W {
        self.variant(TXINTSIZE_A::THRESHOLD_64)
    }
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !(0x07 << 3)) | ((value as u16 & 0x07) << 3);
        self.w
    }
}
#[doc = "Configures the burst request of the TX FIFO.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum DMATXBRSIZEPCLK_A {
    #[doc = "0: The threshold level is 63."]
    THRESHOLD_63 = 0,
    #[doc = "1: The threshold level is 60."]
    THRESHOLD_60 = 1,
    #[doc = "2: The threshold level is 48."]
    THRESHOLD_48 = 2,
    #[doc = "3: The threshold level is 32."]
    THRESHOLD_32 = 3,
    #[doc = "4: The threshold level is 16."]
    THRESHOLD_16 = 4,
    #[doc = "5: The threshold level is 8."]
    THRESHOLD_8 = 5,
    #[doc = "6: The threshold level is 4."]
    THRESHOLD_4 = 6,
    #[doc = "7: The threshold level is 1."]
    THRESHOLD_1 = 7,
}
impl From<DMATXBRSIZEPCLK_A> for u8 {
    #[inline(always)]
    fn from(variant: DMATXBRSIZEPCLK_A) -> Self {
        variant as _
    }
}
#[doc = "Field `dmatxbrsizepclk` reader - Configures the burst request of the TX FIFO."]
pub struct DMATXBRSIZEPCLK_R(crate::FieldReader<u8, DMATXBRSIZEPCLK_A>);
impl DMATXBRSIZEPCLK_R {
    pub(crate) fn new(bits: u8) -> Self {
        DMATXBRSIZEPCLK_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> DMATXBRSIZEPCLK_A {
        match self.bits {
            0 => DMATXBRSIZEPCLK_A::THRESHOLD_63,
            1 => DMATXBRSIZEPCLK_A::THRESHOLD_60,
            2 => DMATXBRSIZEPCLK_A::THRESHOLD_48,
            3 => DMATXBRSIZEPCLK_A::THRESHOLD_32,
            4 => DMATXBRSIZEPCLK_A::THRESHOLD_16,
            5 => DMATXBRSIZEPCLK_A::THRESHOLD_8,
            6 => DMATXBRSIZEPCLK_A::THRESHOLD_4,
            7 => DMATXBRSIZEPCLK_A::THRESHOLD_1,
            _ => unreachable!(),
        }
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_63`"]
    #[inline(always)]
    pub fn is_threshold_63(&self) -> bool {
        **self == DMATXBRSIZEPCLK_A::THRESHOLD_63
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_60`"]
    #[inline(always)]
    pub fn is_threshold_60(&self) -> bool {
        **self == DMATXBRSIZEPCLK_A::THRESHOLD_60
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_48`"]
    #[inline(always)]
    pub fn is_threshold_48(&self) -> bool {
        **self == DMATXBRSIZEPCLK_A::THRESHOLD_48
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_32`"]
    #[inline(always)]
    pub fn is_threshold_32(&self) -> bool {
        **self == DMATXBRSIZEPCLK_A::THRESHOLD_32
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_16`"]
    #[inline(always)]
    pub fn is_threshold_16(&self) -> bool {
        **self == DMATXBRSIZEPCLK_A::THRESHOLD_16
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_8`"]
    #[inline(always)]
    pub fn is_threshold_8(&self) -> bool {
        **self == DMATXBRSIZEPCLK_A::THRESHOLD_8
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_4`"]
    #[inline(always)]
    pub fn is_threshold_4(&self) -> bool {
        **self == DMATXBRSIZEPCLK_A::THRESHOLD_4
    }
    #[doc = "Checks if the value of the field is `THRESHOLD_1`"]
    #[inline(always)]
    pub fn is_threshold_1(&self) -> bool {
        **self == DMATXBRSIZEPCLK_A::THRESHOLD_1
    }
}
impl core::ops::Deref for DMATXBRSIZEPCLK_R {
    type Target = crate::FieldReader<u8, DMATXBRSIZEPCLK_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `dmatxbrsizepclk` writer - Configures the burst request of the TX FIFO."]
pub struct DMATXBRSIZEPCLK_W<'a> {
    w: &'a mut W,
}
impl<'a> DMATXBRSIZEPCLK_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: DMATXBRSIZEPCLK_A) -> &'a mut W {
        self.bits(variant.into())
    }
    #[doc = "The threshold level is 63."]
    #[inline(always)]
    pub fn threshold_63(self) -> &'a mut W {
        self.variant(DMATXBRSIZEPCLK_A::THRESHOLD_63)
    }
    #[doc = "The threshold level is 60."]
    #[inline(always)]
    pub fn threshold_60(self) -> &'a mut W {
        self.variant(DMATXBRSIZEPCLK_A::THRESHOLD_60)
    }
    #[doc = "The threshold level is 48."]
    #[inline(always)]
    pub fn threshold_48(self) -> &'a mut W {
        self.variant(DMATXBRSIZEPCLK_A::THRESHOLD_48)
    }
    #[doc = "The threshold level is 32."]
    #[inline(always)]
    pub fn threshold_32(self) -> &'a mut W {
        self.variant(DMATXBRSIZEPCLK_A::THRESHOLD_32)
    }
    #[doc = "The threshold level is 16."]
    #[inline(always)]
    pub fn threshold_16(self) -> &'a mut W {
        self.variant(DMATXBRSIZEPCLK_A::THRESHOLD_16)
    }
    #[doc = "The threshold level is 8."]
    #[inline(always)]
    pub fn threshold_8(self) -> &'a mut W {
        self.variant(DMATXBRSIZEPCLK_A::THRESHOLD_8)
    }
    #[doc = "The threshold level is 4."]
    #[inline(always)]
    pub fn threshold_4(self) -> &'a mut W {
        self.variant(DMATXBRSIZEPCLK_A::THRESHOLD_4)
    }
    #[doc = "The threshold level is 1."]
    #[inline(always)]
    pub fn threshold_1(self) -> &'a mut W {
        self.variant(DMATXBRSIZEPCLK_A::THRESHOLD_1)
    }
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x07) | (value as u16 & 0x07);
        self.w
    }
}
impl R {
    #[doc = "Bits 3:5 - Threshold for triggering a TX FIFO interrupt."]
    #[inline(always)]
    pub fn txintsize(&self) -> TXINTSIZE_R {
        TXINTSIZE_R::new(((self.bits >> 3) & 0x07) as u8)
    }
    #[doc = "Bits 0:2 - Configures the burst request of the TX FIFO."]
    #[inline(always)]
    pub fn dmatxbrsizepclk(&self) -> DMATXBRSIZEPCLK_R {
        DMATXBRSIZEPCLK_R::new((self.bits & 0x07) as u8)
    }
}
impl W {
    #[doc = "Bits 3:5 - Threshold for triggering a TX FIFO interrupt."]
    #[inline(always)]
    pub fn txintsize(&mut self) -> TXINTSIZE_W {
        TXINTSIZE_W { w: self }
    }
    #[doc = "Bits 0:2 - Configures the burst request of the TX FIFO."]
    #[inline(always)]
    pub fn dmatxbrsizepclk(&mut self) -> DMATXBRSIZEPCLK_W {
        DMATXBRSIZEPCLK_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u16) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "SPITXFIFOCR is the SPI TX FIFO control register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [spitxfifocr](index.html) module"]
pub struct SPITXFIFOCR_SPEC;
impl crate::RegisterSpec for SPITXFIFOCR_SPEC {
    type Ux = u16;
}
#[doc = "`read()` method returns [spitxfifocr::R](R) reader structure"]
impl crate::Readable for SPITXFIFOCR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [spitxfifocr::W](W) writer structure"]
impl crate::Writable for SPITXFIFOCR_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets SPITXFIFOCR to value 0x09"]
impl crate::Resettable for SPITXFIFOCR_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0x09
    }
}
