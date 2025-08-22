#[doc = "Register `I2C_RXCOUNT` reader"]
pub struct R(crate::R<I2C_RXCOUNT_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<I2C_RXCOUNT_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<I2C_RXCOUNT_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<I2C_RXCOUNT_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `I2C_RXCOUNT` writer"]
pub struct W(crate::W<I2C_RXCOUNT_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<I2C_RXCOUNT_SPEC>;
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
impl From<crate::W<I2C_RXCOUNT_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<I2C_RXCOUNT_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `rxcount` reader - Read this register to return the data byte count in receive FIFO, write any value to this register to clear the receive FIFO."]
pub struct RXCOUNT_R(crate::FieldReader<u8, u8>);
impl RXCOUNT_R {
    pub(crate) fn new(bits: u8) -> Self {
        RXCOUNT_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for RXCOUNT_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `rxcount` writer - Read this register to return the data byte count in receive FIFO, write any value to this register to clear the receive FIFO."]
pub struct RXCOUNT_W<'a> {
    w: &'a mut W,
}
impl<'a> RXCOUNT_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x3f) | (value as u32 & 0x3f);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:5 - Read this register to return the data byte count in receive FIFO, write any value to this register to clear the receive FIFO."]
    #[inline(always)]
    pub fn rxcount(&self) -> RXCOUNT_R {
        RXCOUNT_R::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Read this register to return the data byte count in receive FIFO, write any value to this register to clear the receive FIFO."]
    #[inline(always)]
    pub fn rxcount(&mut self) -> RXCOUNT_W {
        RXCOUNT_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "I2C_RXCOUNT is the register for receive FIFO data count.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [i2c_rxcount](index.html) module"]
pub struct I2C_RXCOUNT_SPEC;
impl crate::RegisterSpec for I2C_RXCOUNT_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [i2c_rxcount::R](R) reader structure"]
impl crate::Readable for I2C_RXCOUNT_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [i2c_rxcount::W](W) writer structure"]
impl crate::Writable for I2C_RXCOUNT_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets I2C_RXCOUNT to value 0"]
impl crate::Resettable for I2C_RXCOUNT_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
