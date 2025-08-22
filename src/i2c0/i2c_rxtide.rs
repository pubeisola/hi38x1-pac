#[doc = "Register `I2C_RXTIDE` reader"]
pub struct R(crate::R<I2C_RXTIDE_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<I2C_RXTIDE_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<I2C_RXTIDE_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<I2C_RXTIDE_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `I2C_RXTIDE` writer"]
pub struct W(crate::W<I2C_RXTIDE_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<I2C_RXTIDE_SPEC>;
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
impl From<crate::W<I2C_RXTIDE_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<I2C_RXTIDE_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `rxtide` reader - Sets the trigger limit in receive FIFO for int_rxtide interrupt. When character count in receive FIFO >= rxtide, will trigger FIFO overflow interrupt."]
pub struct RXTIDE_R(crate::FieldReader<u8, u8>);
impl RXTIDE_R {
    pub(crate) fn new(bits: u8) -> Self {
        RXTIDE_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for RXTIDE_R {
    type Target = crate::FieldReader<u8, u8>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `rxtide` writer - Sets the trigger limit in receive FIFO for int_rxtide interrupt. When character count in receive FIFO >= rxtide, will trigger FIFO overflow interrupt."]
pub struct RXTIDE_W<'a> {
    w: &'a mut W,
}
impl<'a> RXTIDE_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u8) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x3f) | (value as u32 & 0x3f);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:5 - Sets the trigger limit in receive FIFO for int_rxtide interrupt. When character count in receive FIFO >= rxtide, will trigger FIFO overflow interrupt."]
    #[inline(always)]
    pub fn rxtide(&self) -> RXTIDE_R {
        RXTIDE_R::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:5 - Sets the trigger limit in receive FIFO for int_rxtide interrupt. When character count in receive FIFO >= rxtide, will trigger FIFO overflow interrupt."]
    #[inline(always)]
    pub fn rxtide(&mut self) -> RXTIDE_W {
        RXTIDE_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "I2C_RXTIDE is the register for receive FIFO overflow limit.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [i2c_rxtide](index.html) module"]
pub struct I2C_RXTIDE_SPEC;
impl crate::RegisterSpec for I2C_RXTIDE_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [i2c_rxtide::R](R) reader structure"]
impl crate::Readable for I2C_RXTIDE_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [i2c_rxtide::W](W) writer structure"]
impl crate::Writable for I2C_RXTIDE_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets I2C_RXTIDE to value 0x01"]
impl crate::Resettable for I2C_RXTIDE_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0x01
    }
}
