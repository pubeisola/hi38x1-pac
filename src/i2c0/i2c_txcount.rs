#[doc = "Register `I2C_TXCOUNT` reader"]
pub struct R(crate::R<I2C_TXCOUNT_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<I2C_TXCOUNT_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<I2C_TXCOUNT_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<I2C_TXCOUNT_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `I2C_TXCOUNT` writer"]
pub struct W(crate::W<I2C_TXCOUNT_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<I2C_TXCOUNT_SPEC>;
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
impl From<crate::W<I2C_TXCOUNT_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<I2C_TXCOUNT_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `txcount` reader - Read this register to return the data byte count in transmit FIFO, write any value to this register to clear the transmit FIFO."]
pub struct TXCOUNT_R(crate::FieldReader<u8, u8>);
impl TXCOUNT_R {
    pub(crate) fn new(bits: u8) -> Self {
        TXCOUNT_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for TXCOUNT_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `txcount` writer - Read this register to return the data byte count in transmit FIFO, write any value to this register to clear the transmit FIFO."]
pub struct TXCOUNT_W<'a> {
    w: &'a mut W,
}
impl<'a> TXCOUNT_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x3f) | (value as u32 & 0x3f);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:5 - Read this register to return the data byte count in transmit FIFO, write any value to this register to clear the transmit FIFO."]
    #[inline(always)]
    pub fn txcount(&self) -> TXCOUNT_R {
        TXCOUNT_R::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Read this register to return the data byte count in transmit FIFO, write any value to this register to clear the transmit FIFO."]
    #[inline(always)]
    pub fn txcount(&mut self) -> TXCOUNT_W {
        TXCOUNT_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "I2C_TXCOUNT is the register for transmit FIFO data count.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [i2c_txcount](index.html) module"]
pub struct I2C_TXCOUNT_SPEC;
impl crate::RegisterSpec for I2C_TXCOUNT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [i2c_txcount::R](R) reader structure"]
impl crate::Readable for I2C_TXCOUNT_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [i2c_txcount::W](W) writer structure"]
impl crate::Writable for I2C_TXCOUNT_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets I2C_TXCOUNT to value 0"]
impl crate::Resettable for I2C_TXCOUNT_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
