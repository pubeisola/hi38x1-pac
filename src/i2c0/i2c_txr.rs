#[doc = "Register `I2C_TXR` reader"]
pub struct R(crate::R<I2C_TXR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<I2C_TXR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<I2C_TXR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<I2C_TXR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `I2C_TXR` writer"]
pub struct W(crate::W<I2C_TXR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<I2C_TXR_SPEC>;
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
impl From<crate::W<I2C_TXR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<I2C_TXR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `i2c_txr` reader - Data TX by the master."]
pub struct I2C_TXR_R(crate::FieldReader<u8, u8>);
impl I2C_TXR_R {
    pub(crate) fn new(bits: u8) -> Self {
        I2C_TXR_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for I2C_TXR_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `i2c_txr` writer - Data TX by the master."]
pub struct I2C_TXR_W<'a> {
    w: &'a mut W,
}
impl<'a> I2C_TXR_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !0xff) | (value as u32 & 0xff);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:7 - Data TX by the master."]
    #[inline(always)]
    pub fn i2c_txr(&self) -> I2C_TXR_R {
        I2C_TXR_R::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Data TX by the master."]
    #[inline(always)]
    pub fn i2c_txr(&mut self) -> I2C_TXR_W {
        I2C_TXR_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "I2C_TXR is the I2C TX data register. It is used to configure the data to be transmitted when the I2C module is working.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [i2c_txr](index.html) module"]
pub struct I2C_TXR_SPEC;
impl crate::RegisterSpec for I2C_TXR_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [i2c_txr::R](R) reader structure"]
impl crate::Readable for I2C_TXR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [i2c_txr::W](W) writer structure"]
impl crate::Writable for I2C_TXR_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets I2C_TXR to value 0"]
impl crate::Resettable for I2C_TXR_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
