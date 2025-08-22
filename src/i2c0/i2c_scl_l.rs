#[doc = "Register `I2C_SCL_L` reader"]
pub struct R(crate::R<I2C_SCL_L_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<I2C_SCL_L_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<I2C_SCL_L_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<I2C_SCL_L_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `I2C_SCL_L` writer"]
pub struct W(crate::W<I2C_SCL_L_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<I2C_SCL_L_SPEC>;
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
impl From<crate::W<I2C_SCL_L_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<I2C_SCL_L_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Field `scl_l` reader - Number of SCL low-level cycles. The actual number of SCL low-level cycles is 2 times the configured value."]
pub struct SCL_L_R(crate::FieldReader<u16, u16>);
impl SCL_L_R {
    pub(crate) fn new(bits: u16) -> Self {
        SCL_L_R(crate::FieldReader::new(bits))
    }
}
impl core::ops::Deref for SCL_L_R {
    type Target = crate::FieldReader<u16, u16>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `scl_l` writer - Number of SCL low-level cycles. The actual number of SCL low-level cycles is 2 times the configured value."]
pub struct SCL_L_W<'a> {
    w: &'a mut W,
}
impl<'a> SCL_L_W<'a> {
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub unsafe fn bits(self, value: u16) -> &'a mut W {
        self.w.bits = (self.w.bits & !0xffff) | (value as u32 & 0xffff);
        self.w
    }
}
impl R {
    #[doc = "Bits 0:15 - Number of SCL low-level cycles. The actual number of SCL low-level cycles is 2 times the configured value."]
    #[inline(always)]
    pub fn scl_l(&self) -> SCL_L_R {
        SCL_L_R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Number of SCL low-level cycles. The actual number of SCL low-level cycles is 2 times the configured value."]
    #[inline(always)]
    pub fn scl_l(&mut self) -> SCL_L_W {
        SCL_L_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "I2C_SCL_L is the I2C SCL low-level cycle count register. It is used to configure the number of SCL low-level cycles when the I2C module is working.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [i2c_scl_l](index.html) module"]
pub struct I2C_SCL_L_SPEC;
impl crate::RegisterSpec for I2C_SCL_L_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [i2c_scl_l::R](R) reader structure"]
impl crate::Readable for I2C_SCL_L_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [i2c_scl_l::W](W) writer structure"]
impl crate::Writable for I2C_SCL_L_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets I2C_SCL_L to value 0"]
impl crate::Resettable for I2C_SCL_L_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
