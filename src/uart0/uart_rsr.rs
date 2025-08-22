#[doc = "Register `UART_RSR` reader"]
pub struct R(crate::R<UART_RSR_SPEC>);
impl core::ops::Deref for R {
    type Target = crate::R<UART_RSR_SPEC>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl From<crate::R<UART_RSR_SPEC>> for R {
    #[inline(always)]
    fn from(reader: crate::R<UART_RSR_SPEC>) -> Self {
        R(reader)
    }
}
#[doc = "Register `UART_RSR` writer"]
pub struct W(crate::W<UART_RSR_SPEC>);
impl core::ops::Deref for W {
    type Target = crate::W<UART_RSR_SPEC>;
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
impl From<crate::W<UART_RSR_SPEC>> for W {
    #[inline(always)]
    fn from(writer: crate::W<UART_RSR_SPEC>) -> Self {
        W(writer)
    }
}
#[doc = "Overflow error status and clear.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OE_A {
    #[doc = "0: No overflow error occurs."]
    NO_ERROR = 0,
    #[doc = "1: An overflow error occurs."]
    HAS_ERROR = 1,
}
impl From<OE_A> for bool {
    #[inline(always)]
    fn from(variant: OE_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `oe` reader - Overflow error status and clear."]
pub struct OE_R(crate::FieldReader<bool, OE_A>);
impl OE_R {
    pub(crate) fn new(bits: bool) -> Self {
        OE_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> OE_A {
        match self.bits {
            false => OE_A::NO_ERROR,
            true => OE_A::HAS_ERROR,
        }
    }
    #[doc = "Checks if the value of the field is `NO_ERROR`"]
    #[inline(always)]
    pub fn is_no_error(&self) -> bool {
        **self == OE_A::NO_ERROR
    }
    #[doc = "Checks if the value of the field is `HAS_ERROR`"]
    #[inline(always)]
    pub fn is_has_error(&self) -> bool {
        **self == OE_A::HAS_ERROR
    }
}
impl core::ops::Deref for OE_R {
    type Target = crate::FieldReader<bool, OE_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `oe` writer - Overflow error status and clear."]
pub struct OE_W<'a> {
    w: &'a mut W,
}
impl<'a> OE_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: OE_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "No overflow error occurs."]
    #[inline(always)]
    pub fn no_error(self) -> &'a mut W {
        self.variant(OE_A::NO_ERROR)
    }
    #[doc = "An overflow error occurs."]
    #[inline(always)]
    pub fn has_error(self) -> &'a mut W {
        self.variant(OE_A::HAS_ERROR)
    }
    #[doc = r"Sets the field bit"]
    #[inline(always)]
    pub fn set_bit(self) -> &'a mut W {
        self.bit(true)
    }
    #[doc = r"Clears the field bit"]
    #[inline(always)]
    pub fn clear_bit(self) -> &'a mut W {
        self.bit(false)
    }
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub fn bit(self, value: bool) -> &'a mut W {
        self.w.bits = (self.w.bits & !(0x01 << 3)) | ((value as u8 & 0x01) << 3);
        self.w
    }
}
#[doc = "OBreak error status and clear.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BE_A {
    #[doc = "0: No break error occurs."]
    NO_ERROR = 0,
    #[doc = "1: A break error occurs."]
    HAS_ERROR = 1,
}
impl From<BE_A> for bool {
    #[inline(always)]
    fn from(variant: BE_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `be` reader - OBreak error status and clear."]
pub struct BE_R(crate::FieldReader<bool, BE_A>);
impl BE_R {
    pub(crate) fn new(bits: bool) -> Self {
        BE_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> BE_A {
        match self.bits {
            false => BE_A::NO_ERROR,
            true => BE_A::HAS_ERROR,
        }
    }
    #[doc = "Checks if the value of the field is `NO_ERROR`"]
    #[inline(always)]
    pub fn is_no_error(&self) -> bool {
        **self == BE_A::NO_ERROR
    }
    #[doc = "Checks if the value of the field is `HAS_ERROR`"]
    #[inline(always)]
    pub fn is_has_error(&self) -> bool {
        **self == BE_A::HAS_ERROR
    }
}
impl core::ops::Deref for BE_R {
    type Target = crate::FieldReader<bool, BE_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `be` writer - OBreak error status and clear."]
pub struct BE_W<'a> {
    w: &'a mut W,
}
impl<'a> BE_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: BE_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "No break error occurs."]
    #[inline(always)]
    pub fn no_error(self) -> &'a mut W {
        self.variant(BE_A::NO_ERROR)
    }
    #[doc = "A break error occurs."]
    #[inline(always)]
    pub fn has_error(self) -> &'a mut W {
        self.variant(BE_A::HAS_ERROR)
    }
    #[doc = r"Sets the field bit"]
    #[inline(always)]
    pub fn set_bit(self) -> &'a mut W {
        self.bit(true)
    }
    #[doc = r"Clears the field bit"]
    #[inline(always)]
    pub fn clear_bit(self) -> &'a mut W {
        self.bit(false)
    }
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub fn bit(self, value: bool) -> &'a mut W {
        self.w.bits = (self.w.bits & !(0x01 << 2)) | ((value as u8 & 0x01) << 2);
        self.w
    }
}
#[doc = "Parity error status and clear.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PE_A {
    #[doc = "0: No parity error occurs."]
    NO_ERROR = 0,
    #[doc = "1: A parity error of the received data occurs."]
    HAS_ERROR = 1,
}
impl From<PE_A> for bool {
    #[inline(always)]
    fn from(variant: PE_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `pe` reader - Parity error status and clear."]
pub struct PE_R(crate::FieldReader<bool, PE_A>);
impl PE_R {
    pub(crate) fn new(bits: bool) -> Self {
        PE_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> PE_A {
        match self.bits {
            false => PE_A::NO_ERROR,
            true => PE_A::HAS_ERROR,
        }
    }
    #[doc = "Checks if the value of the field is `NO_ERROR`"]
    #[inline(always)]
    pub fn is_no_error(&self) -> bool {
        **self == PE_A::NO_ERROR
    }
    #[doc = "Checks if the value of the field is `HAS_ERROR`"]
    #[inline(always)]
    pub fn is_has_error(&self) -> bool {
        **self == PE_A::HAS_ERROR
    }
}
impl core::ops::Deref for PE_R {
    type Target = crate::FieldReader<bool, PE_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `pe` writer - Parity error status and clear."]
pub struct PE_W<'a> {
    w: &'a mut W,
}
impl<'a> PE_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: PE_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "No parity error occurs."]
    #[inline(always)]
    pub fn no_error(self) -> &'a mut W {
        self.variant(PE_A::NO_ERROR)
    }
    #[doc = "A parity error of the received data occurs."]
    #[inline(always)]
    pub fn has_error(self) -> &'a mut W {
        self.variant(PE_A::HAS_ERROR)
    }
    #[doc = r"Sets the field bit"]
    #[inline(always)]
    pub fn set_bit(self) -> &'a mut W {
        self.bit(true)
    }
    #[doc = r"Clears the field bit"]
    #[inline(always)]
    pub fn clear_bit(self) -> &'a mut W {
        self.bit(false)
    }
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub fn bit(self, value: bool) -> &'a mut W {
        self.w.bits = (self.w.bits & !(0x01 << 1)) | ((value as u8 & 0x01) << 1);
        self.w
    }
}
#[doc = "Frame error status and clear.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FE_A {
    #[doc = "0: No frame error is detected."]
    NO_ERROR = 0,
    #[doc = "1: An error occurs at the stop bit of the received data."]
    HAS_ERROR = 1,
}
impl From<FE_A> for bool {
    #[inline(always)]
    fn from(variant: FE_A) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `fe` reader - Frame error status and clear."]
pub struct FE_R(crate::FieldReader<bool, FE_A>);
impl FE_R {
    pub(crate) fn new(bits: bool) -> Self {
        FE_R(crate::FieldReader::new(bits))
    }
    #[doc = r"Get enumerated values variant"]
    #[inline(always)]
    pub fn variant(&self) -> FE_A {
        match self.bits {
            false => FE_A::NO_ERROR,
            true => FE_A::HAS_ERROR,
        }
    }
    #[doc = "Checks if the value of the field is `NO_ERROR`"]
    #[inline(always)]
    pub fn is_no_error(&self) -> bool {
        **self == FE_A::NO_ERROR
    }
    #[doc = "Checks if the value of the field is `HAS_ERROR`"]
    #[inline(always)]
    pub fn is_has_error(&self) -> bool {
        **self == FE_A::HAS_ERROR
    }
}
impl core::ops::Deref for FE_R {
    type Target = crate::FieldReader<bool, FE_A>;
    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[doc = "Field `fe` writer - Frame error status and clear."]
pub struct FE_W<'a> {
    w: &'a mut W,
}
impl<'a> FE_W<'a> {
    #[doc = r"Writes `variant` to the field"]
    #[inline(always)]
    pub fn variant(self, variant: FE_A) -> &'a mut W {
        self.bit(variant.into())
    }
    #[doc = "No frame error is detected."]
    #[inline(always)]
    pub fn no_error(self) -> &'a mut W {
        self.variant(FE_A::NO_ERROR)
    }
    #[doc = "An error occurs at the stop bit of the received data."]
    #[inline(always)]
    pub fn has_error(self) -> &'a mut W {
        self.variant(FE_A::HAS_ERROR)
    }
    #[doc = r"Sets the field bit"]
    #[inline(always)]
    pub fn set_bit(self) -> &'a mut W {
        self.bit(true)
    }
    #[doc = r"Clears the field bit"]
    #[inline(always)]
    pub fn clear_bit(self) -> &'a mut W {
        self.bit(false)
    }
    #[doc = r"Writes raw bits to the field"]
    #[inline(always)]
    pub fn bit(self, value: bool) -> &'a mut W {
        self.w.bits = (self.w.bits & !0x01) | (value as u8 & 0x01);
        self.w
    }
}
impl R {
    #[doc = "Bit 3 - Overflow error status and clear."]
    #[inline(always)]
    pub fn oe(&self) -> OE_R {
        OE_R::new(((self.bits >> 3) & 0x01) != 0)
    }
    #[doc = "Bit 2 - OBreak error status and clear."]
    #[inline(always)]
    pub fn be(&self) -> BE_R {
        BE_R::new(((self.bits >> 2) & 0x01) != 0)
    }
    #[doc = "Bit 1 - Parity error status and clear."]
    #[inline(always)]
    pub fn pe(&self) -> PE_R {
        PE_R::new(((self.bits >> 1) & 0x01) != 0)
    }
    #[doc = "Bit 0 - Frame error status and clear."]
    #[inline(always)]
    pub fn fe(&self) -> FE_R {
        FE_R::new((self.bits & 0x01) != 0)
    }
}
impl W {
    #[doc = "Bit 3 - Overflow error status and clear."]
    #[inline(always)]
    pub fn oe(&mut self) -> OE_W {
        OE_W { w: self }
    }
    #[doc = "Bit 2 - OBreak error status and clear."]
    #[inline(always)]
    pub fn be(&mut self) -> BE_W {
        BE_W { w: self }
    }
    #[doc = "Bit 1 - Parity error status and clear."]
    #[inline(always)]
    pub fn pe(&mut self) -> PE_W {
        PE_W { w: self }
    }
    #[doc = "Bit 0 - Frame error status and clear."]
    #[inline(always)]
    pub fn fe(&mut self) -> FE_W {
        FE_W { w: self }
    }
    #[doc = "Writes raw bits to the register."]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u8) -> &mut Self {
        self.0.bits(bits);
        self
    }
}
#[doc = "UART_RSR is the RX status register or error clear register.\n\nThis register you can [`read`](crate::generic::Reg::read), [`write_with_zero`](crate::generic::Reg::write_with_zero), [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`modify`](crate::generic::Reg::modify). See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [uart_rsr](index.html) module"]
pub struct UART_RSR_SPEC;
impl crate::RegisterSpec for UART_RSR_SPEC {
    type Ux = u8;
}
#[doc = "`read()` method returns [uart_rsr::R](R) reader structure"]
impl crate::Readable for UART_RSR_SPEC {
    type Reader = R;
}
#[doc = "`write(|w| ..)` method takes [uart_rsr::W](W) writer structure"]
impl crate::Writable for UART_RSR_SPEC {
    type Writer = W;
}
#[doc = "`reset()` method sets UART_RSR to value 0"]
impl crate::Resettable for UART_RSR_SPEC {
    #[inline(always)]
    fn reset_value() -> Self::Ux {
        0
    }
}
