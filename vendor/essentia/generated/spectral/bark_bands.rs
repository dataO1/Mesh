/// This algorithm computes energy in Bark bands of a spectrum. The band frequencies
/// are: [0.0, 50.0, 100.0, 150.0, 200.0, 300.0, 400.0, 510.0, 630.0, 770.0, 920.0,
/// 1080.0, 1270.0, 1480.0, 1720.0, 2000.0, 2320.0, 2700.0, 3150.0, 3700.0, 4400.0,
/// 5300.0, 6400.0, 7700.0, 9500.0, 12000.0, 15500.0, 20500.0, 27000.0]. The
/// first two Bark bands [0,100] and [100,200] have been split in half for better
/// resolution (because of an observed better performance in beat detection). For
/// each bark band the power-spectrum (mag-squared) is summed.
///
/// This algorithm uses FrequencyBands and thus inherits its input requirements
/// and exceptions.
///
/// References:
///   [1] The Bark Frequency Scale,
///   http://ccrma.stanford.edu/~jos/bbt/Bark_Frequency_Scale.html
#[allow(dead_code)]
pub struct BarkBands<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> BarkBands<'a, crate::Initialized> {
    /// Sets the `numberBands` parameter.
    ///
    /// the number of desired barkbands
    pub fn number_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberBands", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<BarkBands<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(BarkBands {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> BarkBands<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<BarkBandsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(BarkBandsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for BarkBands<'a, crate::Initialized> {
    type Output = BarkBands<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BarkBands")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BarkBandsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BarkBandsResult<'algorithm, 'result> {
    /// Get the `bands` output from the computation result.
    ///
    /// # Description
    ///
    /// the energy of the bark bands
    pub fn bands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("bands")?)
    }
}
