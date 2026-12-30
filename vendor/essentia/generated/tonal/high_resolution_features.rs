/// This algorithm computes high-resolution chroma features from an HPCP vector. The
/// vector's size must be a multiple of 12 and it is recommended that it be larger
/// than 120. In otherwords, the HPCP's resolution should be 10 Cents or more.
/// The high-resolution features being computed are:
///
///   - Equal-temperament deviation: a measure of the deviation of HPCP local maxima
/// with respect to equal-tempered bins. This is done by:
///  a) Computing local maxima of HPCP vector
///  b) Computing the deviations from equal-tempered (abs) bins and their average
///
///   - Non-tempered energy ratio: the ratio betwen the energy on non-tempered bins
/// and the total energy, computed from the HPCP average
///
///   - Non-tempered peak energy ratio: the ratio betwen the energy on non tempered
/// peaks and the total energy, computed from the HPCP average
///
/// HighFrequencyFeatures is intended to be used in conjunction with HPCP algorithm.
/// Any input vector which size is not a positive multiple of 12, will raise an
/// exception.
///
/// References:
///   [1] E. Gómez and P. Herrera, "Comparative Analysis of Music Recordings
///   from Western and Non-Western traditions by Automatic Tonal Feature
///   Extraction," Empirical Musicology Review, vol. 3, pp. 140–156, 2008.
///
///   [2] https://en.wikipedia.org/wiki/Equal_temperament
#[allow(dead_code)]
pub struct HighResolutionFeatures<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> HighResolutionFeatures<'a, crate::Initialized> {
    /// Sets the `maxPeaks` parameter.
    ///
    /// maximum number of HPCP peaks to consider when calculating outputs
    pub fn max_peaks(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxPeaks", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        HighResolutionFeatures<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(HighResolutionFeatures {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> HighResolutionFeatures<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `hpcp`: the HPCPs, preferably of size >= 120
    pub fn compute(
        &mut self,
        hpcp: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<HighResolutionFeaturesResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("hpcp", hpcp)?;
        Ok(HighResolutionFeaturesResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for HighResolutionFeatures<'a, crate::Initialized> {
    type Output = HighResolutionFeatures<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("HighResolutionFeatures")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct HighResolutionFeaturesResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> HighResolutionFeaturesResult<'algorithm, 'result> {
    /// Get the `equalTemperedDeviation` output from the computation result.
    ///
    /// # Description
    ///
    /// measure of the deviation of HPCP local maxima with respect to equal-tempered
    /// bins
    pub fn equal_tempered_deviation(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("equalTemperedDeviation")?)
    }
    /// Get the `nonTemperedPeaksEnergyRatio` output from the computation result.
    ///
    /// # Description
    ///
    /// ratio between the energy on non-tempered peaks and the total energy
    pub fn non_tempered_peaks_energy_ratio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("nonTemperedPeaksEnergyRatio")?)
    }
    /// Get the `nonTemperedEnergyRatio` output from the computation result.
    ///
    /// # Description
    ///
    /// ratio between the energy on non-tempered bins and the total energy
    pub fn non_tempered_energy_ratio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("nonTemperedEnergyRatio")?)
    }
}
