/// This algorithm performs basic arithmetical operations element by element given
/// two arrays.
/// Note:
///   - using this algorithm in streaming mode can cause diamond shape graphs which
/// have not been tested with the current scheduler. There is NO GUARANTEE of its
/// correct work for diamond shape graphs.
///   - for y=0, x/y is invalid
#[allow(dead_code)]
pub struct BinaryOperatorStream<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> BinaryOperatorStream<'a, crate::Initialized> {
    /// Sets the `type` parameter.
    ///
    /// the type of the binary operator to apply to the input arrays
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
        BinaryOperatorStream<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(BinaryOperatorStream {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> BinaryOperatorStream<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array_2`: the second operand input array
    /// * `array_1`: the first operand input array
    pub fn compute(
        &mut self,
        array_2: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        array_1: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<BinaryOperatorStreamResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array_2", array_2)?;
        self.algorithm.set_input("array_1", array_1)?;
        Ok(BinaryOperatorStreamResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for BinaryOperatorStream<'a, crate::Initialized> {
    type Output = BinaryOperatorStream<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BinaryOperatorStream")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BinaryOperatorStreamResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BinaryOperatorStreamResult<'algorithm, 'result> {
    /// Get the `array` output from the computation result.
    ///
    /// # Description
    ///
    /// the array containing the result of binary operation
    pub fn array(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("array")?)
    }
}
