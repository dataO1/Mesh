/// This algorithm performs basic arithmetical operations element by element given
/// an array.
/// Note:
///   - log and ln are equivalent to the natural logarithm
///   - for log, ln, log10 and lin2db, x is clipped to 1e-30 for x<1e-30
///   - for x<0, sqrt(x) is invalid
///   - scale and shift parameters define linear transformation to be applied to the
/// resulting elements
#[allow(dead_code)]
pub struct UnaryOperator<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> UnaryOperator<'a, crate::Initialized> {
    /// Sets the `scale` parameter.
    ///
    /// multiply result by factor
    pub fn scale(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("scale", value)?;
        Ok(self)
    }
    /// Sets the `shift` parameter.
    ///
    /// shift result by value (add value)
    pub fn shift(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("shift", value)?;
        Ok(self)
    }
    /// Sets the `type` parameter.
    ///
    /// the type of the unary operator to apply to input array
    pub fn type_(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("type", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        UnaryOperator<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(UnaryOperator {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> UnaryOperator<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<UnaryOperatorResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(UnaryOperatorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for UnaryOperator<'a, crate::Initialized> {
    type Output = UnaryOperator<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("UnaryOperator")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct UnaryOperatorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> UnaryOperatorResult<'algorithm, 'result> {
    /// Get the `array` output from the computation result.
    ///
    /// # Description
    ///
    /// the input array transformed by unary operation
    pub fn array(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("array")?)
    }
}
