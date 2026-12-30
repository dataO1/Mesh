/// This algorithm computes the absolute value of each element in a vector of
/// complex numbers.
///
/// References:
///   [1] Complex Modulus -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/ComplexModulus.html
///
///   [2] Complex number - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/
/// Complex_numbers#Absolute_value.2C_conjugation_and_distance.
#[allow(dead_code)]
pub struct Magnitude<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Magnitude<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Magnitude<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Magnitude {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Magnitude<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `complex`: the input vector of complex numbers
    pub fn compute(
        &mut self,
        complex: impl crate::data::TryIntoDataContainer<crate::phantom::VectorComplex>,
    ) -> Result<MagnitudeResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("complex", complex)?;
        Ok(MagnitudeResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Magnitude<'a, crate::Initialized> {
    type Output = Magnitude<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Magnitude")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MagnitudeResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MagnitudeResult<'algorithm, 'result> {
    /// Get the `magnitude` output from the computation result.
    ///
    /// # Description
    ///
    /// the magnitudes of the input vector
    pub fn magnitude(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("magnitude")?)
    }
}
