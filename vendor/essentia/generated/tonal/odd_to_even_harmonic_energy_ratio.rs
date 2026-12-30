/// This algorithm computes the ratio between a signal's odd and even harmonic
/// energy given the signal's harmonic peaks. The odd to even harmonic energy ratio
/// is a measure allowing to distinguish odd-harmonic-energy predominant sounds
/// (such as from a clarinet) from equally important even-harmonic-energy sounds
/// (such as from a trumpet). The required harmonic frequencies and magnitudes can
/// be computed by the HarmonicPeaks algorithm.
/// In the case when the even energy is zero, which may happen when only even
/// harmonics where found or when only one peak was found, the algorithm outputs
/// the maximum real number possible. Therefore, this algorithm should be used in
/// conjunction with the harmonic peaks algorithm.
/// If no peaks are supplied, the algorithm outputs a value of one, assuming either
/// the spectrum was flat or it was silent.
///
/// An exception is thrown if the input frequency and magnitude vectors have
/// different size. Finally, an exception is thrown if the frequency and magnitude
/// vectors are not ordered by ascending frequency.
///
/// References:
///   [1] K. D. Martin and Y. E. Kim, "Musical instrument identification:
///   A pattern-recognition approach," The Journal of the Acoustical Society of
///   America, vol. 104, no. 3, pp. 1768–1768, 1998.
///
///   [2] K. Ringgenberg et al., "Musical Instrument Recognition,"
///   http://cnx.org/content/col10313/1.3/pdf
#[allow(dead_code)]
pub struct OddToEvenHarmonicEnergyRatio<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> OddToEvenHarmonicEnergyRatio<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        OddToEvenHarmonicEnergyRatio<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(OddToEvenHarmonicEnergyRatio {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> OddToEvenHarmonicEnergyRatio<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frequencies`: the frequencies of the harmonic peaks (at least two frequencies
    /// in frequency ascending order)
    /// * `magnitudes`: the magnitudes of the harmonic peaks (at least two magnitudes in
    /// frequency ascending order)
    pub fn compute(
        &mut self,
        frequencies: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        magnitudes: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<
        OddToEvenHarmonicEnergyRatioResult<'a, '_>,
        crate::algorithm::ComputeError,
    > {
        self.algorithm.set_input("frequencies", frequencies)?;
        self.algorithm.set_input("magnitudes", magnitudes)?;
        Ok(OddToEvenHarmonicEnergyRatioResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for OddToEvenHarmonicEnergyRatio<'a, crate::Initialized> {
    type Output = OddToEvenHarmonicEnergyRatio<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("OddToEvenHarmonicEnergyRatio")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct OddToEvenHarmonicEnergyRatioResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> OddToEvenHarmonicEnergyRatioResult<'algorithm, 'result> {
    /// Get the `oddToEvenHarmonicEnergyRatio` output from the computation result.
    ///
    /// # Description
    ///
    /// the ratio between the odd and even harmonic energies of the given harmonic peaks
    pub fn odd_to_even_harmonic_energy_ratio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("oddToEvenHarmonicEnergyRatio")?)
    }
}
