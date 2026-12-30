/// This algorithm computes the magnitude spectrum of an array of Reals. The
/// resulting magnitude spectrum has a size which is half the size of the input
/// array plus one. Bins contain raw (linear) magnitude values.
///
/// References:
///   [1] Frequency spectrum - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Frequency_spectrum
#[allow(dead_code)]
pub struct Spectrum<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Spectrum<'a, crate::Initialized> {
    /// Sets the `size` parameter.
    ///
    /// the expected size of the input audio signal (this is an optional parameter to
    /// optimize memory allocation)
    pub fn size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("size", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Spectrum<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Spectrum {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Spectrum<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SpectrumResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(SpectrumResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Spectrum<'a, crate::Initialized> {
    type Output = Spectrum<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Spectrum")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SpectrumResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SpectrumResult<'algorithm, 'result> {
    /// Get the `spectrum` output from the computation result.
    ///
    /// # Description
    ///
    /// magnitude spectrum of the input audio signal
    pub fn spectrum(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectrum")?)
    }
}
