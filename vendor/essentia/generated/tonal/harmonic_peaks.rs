/// This algorithm finds the harmonic peaks of a signal given its spectral peaks and
/// its fundamental frequency.
/// Note:
///   - "tolerance" parameter defines the allowed fixed deviation from ideal
/// harmonics, being a percentage over the F0. For example: if the F0 is 100Hz you
/// may decide to allow a deviation of 20%, that is a fixed deviation of 20Hz; for
/// the harmonic series it is: [180-220], [280-320], [380-420], etc.
///   - If "pitch" is zero, it means its value is unknown, or the sound is
/// unpitched, and in that case the HarmonicPeaks algorithm returns an empty vector.
///   - The output frequency and magnitude vectors are of size "maxHarmonics". If
/// a particular harmonic was not found among spectral peaks, its ideal frequency
/// value is output together with 0 magnitude.
/// This algorithm is intended to receive its "frequencies" and "magnitudes" inputs
/// from the SpectralPeaks algorithm.
///   - When input vectors differ in size or are empty, an exception is thrown.
/// Input vectors must be ordered by ascending frequency excluding DC components and
/// not contain duplicates, otherwise an exception is thrown.
///
/// References:
///   [1] Harmonic Spectrum - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Harmonic_spectrum
#[allow(dead_code)]
pub struct HarmonicPeaks<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> HarmonicPeaks<'a, crate::Initialized> {
    /// Sets the `tolerance` parameter.
    ///
    /// the allowed ratio deviation from ideal harmonics
    pub fn tolerance(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tolerance", value)?;
        Ok(self)
    }
    /// Sets the `maxHarmonics` parameter.
    ///
    /// the number of harmonics to return including F0
    pub fn max_harmonics(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxHarmonics", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        HarmonicPeaks<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(HarmonicPeaks {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> HarmonicPeaks<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `pitch`: an estimate of the fundamental frequency of the signal [Hz]
    /// * `magnitudes`: the magnitudes of the spectral peaks (ascending frequency order)
    /// * `frequencies`: the frequencies of the spectral peaks [Hz] (ascending order)
    pub fn compute(
        &mut self,
        pitch: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<HarmonicPeaksResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("pitch", pitch)?;
        self.algorithm.set_input("magnitudes", magnitudes)?;
        self.algorithm.set_input("frequencies", frequencies)?;
        Ok(HarmonicPeaksResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for HarmonicPeaks<'a, crate::Initialized> {
    type Output = HarmonicPeaks<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("HarmonicPeaks")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct HarmonicPeaksResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> HarmonicPeaksResult<'algorithm, 'result> {
    /// Get the `harmonicFrequencies` output from the computation result.
    ///
    /// # Description
    ///
    /// the frequencies of harmonic peaks [Hz]
    pub fn harmonic_frequencies(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("harmonicFrequencies")?)
    }
    /// Get the `harmonicMagnitudes` output from the computation result.
    ///
    /// # Description
    ///
    /// the magnitudes of harmonic peaks
    pub fn harmonic_magnitudes(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("harmonicMagnitudes")?)
    }
}
