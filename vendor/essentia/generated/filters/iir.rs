/// This algorithm implements a standard IIR filter. It filters the data in the
/// input vector with the filter described by parameter vectors 'numerator' and
/// 'denominator' to create the output filtered vector. In the literature, the
/// numerator is often referred to as the 'B' coefficients and the denominator as
/// the 'A' coefficients.
///
/// The filter is a Direct Form II Transposed implementation of the standard
/// difference equation:
///   a(0)*y(n) = b(0)*x(n) + b(1)*x(n-1) + ... + b(nb-1)*x(n-nb+1) - a(1)*y(n-1)
/// - ... - a(nb-1)*y(n-na+1)
///
/// This algorithm maintains a state which is the state of the delays. One should
/// call the reset() method to reinitialize the state to all zeros.
///
/// An exception is thrown if the "numerator" or "denominator" parameters are
/// empty. An exception is also thrown if the first coefficient of the "denominator"
/// parameter is 0.
///
/// References:
///   [1] Smith, J.O.  Introduction to Digital Filters with Audio Applications,
///   http://ccrma-www.stanford.edu/~jos/filters/
///
///   [2] Infinite Impulse Response - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/IIR
#[allow(dead_code)]
pub struct Iir<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Iir<'a, crate::Initialized> {
    /// Sets the `denominator` parameter.
    ///
    /// the list of coefficients of the denominator. Often referred to as the A
    /// coefficient vector.
    pub fn denominator(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("denominator", value)?;
        Ok(self)
    }
    /// Sets the `numerator` parameter.
    ///
    /// the list of coefficients of the numerator. Often referred to as the B
    /// coefficient vector.
    pub fn numerator(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numerator", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Iir<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Iir {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Iir<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<IirResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(IirResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Iir<'a, crate::Initialized> {
    type Output = Iir<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("IIR")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct IirResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> IirResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the filtered signal
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
