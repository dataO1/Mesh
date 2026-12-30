/// This algorithm extracts all low-level spectral features, which do not require an
/// equal-loudness filter for their computation, from an audio signal
#[allow(dead_code)]
pub struct LowLevelSpectralExtractor<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> LowLevelSpectralExtractor<'a, crate::Initialized> {
    /// Sets the `hopSize` parameter.
    ///
    /// the hop size for computing low level features
    pub fn hop_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("hopSize", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the audio sampling rate
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the frame size for computing low level features
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        LowLevelSpectralExtractor<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(LowLevelSpectralExtractor {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> LowLevelSpectralExtractor<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the audio input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<
        LowLevelSpectralExtractorResult<'a, '_>,
        crate::algorithm::ComputeError,
    > {
        self.algorithm.set_input("signal", signal)?;
        Ok(LowLevelSpectralExtractorResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for LowLevelSpectralExtractor<'a, crate::Initialized> {
    type Output = LowLevelSpectralExtractor<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("LowLevelSpectralExtractor")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct LowLevelSpectralExtractorResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> LowLevelSpectralExtractorResult<'algorithm, 'result> {
    /// Get the `pitch_salience` output from the computation result.
    ///
    /// # Description
    ///
    /// See PitchSalience algorithm documentation
    pub fn pitch_salience(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch_salience")?)
    }
    /// Get the `spectral_energyband_middle_high` output from the computation result.
    ///
    /// # Description
    ///
    /// Energy in band (800,4000] Hz. See EnergyBand algorithm documentation
    pub fn spectral_energyband_middle_high(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_energyband_middle_high")?)
    }
    /// Get the `spectral_rolloff` output from the computation result.
    ///
    /// # Description
    ///
    /// See RollOff algorithm documentation
    pub fn spectral_rolloff(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_rolloff")?)
    }
    /// Get the `spectral_energyband_middle_low` output from the computation result.
    ///
    /// # Description
    ///
    /// Energy in band (150,800] Hz.See EnergyBand algorithm documentation
    pub fn spectral_energyband_middle_low(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_energyband_middle_low")?)
    }
    /// Get the `zerocrossingrate` output from the computation result.
    ///
    /// # Description
    ///
    /// See ZeroCrossingRate algorithm documentation
    pub fn zerocrossingrate(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("zerocrossingrate")?)
    }
    /// Get the `barkbands_spread` output from the computation result.
    ///
    /// # Description
    ///
    /// spread from barkbands. See DistributionShape algorithm documentation
    pub fn barkbands_spread(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("barkbands_spread")?)
    }
    /// Get the `spectral_rms` output from the computation result.
    ///
    /// # Description
    ///
    /// See RMS algorithm documentation
    pub fn spectral_rms(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_rms")?)
    }
    /// Get the `silence_rate_60dB` output from the computation result.
    ///
    /// # Description
    ///
    /// See SilenceRate algorithm documentation
    pub fn silence_rate_60_d_b(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("silence_rate_60dB")?)
    }
    /// Get the `spectral_decrease` output from the computation result.
    ///
    /// # Description
    ///
    /// See Decrease algorithm documentation
    pub fn spectral_decrease(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_decrease")?)
    }
    /// Get the `spectral_energy` output from the computation result.
    ///
    /// # Description
    ///
    /// See Energy algorithm documentation
    pub fn spectral_energy(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_energy")?)
    }
    /// Get the `pitch` output from the computation result.
    ///
    /// # Description
    ///
    /// See PitchYinFFT algorithm documentation
    pub fn pitch(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch")?)
    }
    /// Get the `spectral_energyband_high` output from the computation result.
    ///
    /// # Description
    ///
    /// Energy in band (4000,20000] Hz. See EnergyBand algorithm documentation
    pub fn spectral_energyband_high(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_energyband_high")?)
    }
    /// Get the `silence_rate_30dB` output from the computation result.
    ///
    /// # Description
    ///
    /// See SilenceRate algorithm documentation
    pub fn silence_rate_30_d_b(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("silence_rate_30dB")?)
    }
    /// Get the `inharmonicity` output from the computation result.
    ///
    /// # Description
    ///
    /// See Inharmonicity algorithm documentation
    pub fn inharmonicity(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("inharmonicity")?)
    }
    /// Get the `oddtoevenharmonicenergyratio` output from the computation result.
    ///
    /// # Description
    ///
    /// See OddToEvenHarmonicEnergyRatio algorithm documentation
    pub fn oddtoevenharmonicenergyratio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("oddtoevenharmonicenergyratio")?)
    }
    /// Get the `barkbands` output from the computation result.
    ///
    /// # Description
    ///
    /// spectral energy at each bark band. See BarkBands alogithm
    pub fn barkbands(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("barkbands")?)
    }
    /// Get the `spectral_flatness_db` output from the computation result.
    ///
    /// # Description
    ///
    /// See flatnessDB algorithm documentation
    pub fn spectral_flatness_db(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_flatness_db")?)
    }
    /// Get the `spectral_complexity` output from the computation result.
    ///
    /// # Description
    ///
    /// See Spectral algorithm documentation
    pub fn spectral_complexity(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_complexity")?)
    }
    /// Get the `barkbands_kurtosis` output from the computation result.
    ///
    /// # Description
    ///
    /// kurtosis from bark bands. See DistributionShape algorithm documentation
    pub fn barkbands_kurtosis(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("barkbands_kurtosis")?)
    }
    /// Get the `spectral_crest` output from the computation result.
    ///
    /// # Description
    ///
    /// See Crest algorithm documentation
    pub fn spectral_crest(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_crest")?)
    }
    /// Get the `spectral_energyband_low` output from the computation result.
    ///
    /// # Description
    ///
    /// Energy in band (20,150] Hz. See EnergyBand algorithm documentation
    pub fn spectral_energyband_low(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_energyband_low")?)
    }
    /// Get the `pitch_instantaneous_confidence` output from the computation result.
    ///
    /// # Description
    ///
    /// See PitchYinFFT algorithm documentation
    pub fn pitch_instantaneous_confidence(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("pitch_instantaneous_confidence")?)
    }
    /// Get the `silence_rate_20dB` output from the computation result.
    ///
    /// # Description
    ///
    /// See SilenceRate algorithm documentation
    pub fn silence_rate_20_d_b(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("silence_rate_20dB")?)
    }
    /// Get the `barkbands_skewness` output from the computation result.
    ///
    /// # Description
    ///
    /// skewness from bark bands. See DistributionShape algorithm documentation
    pub fn barkbands_skewness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("barkbands_skewness")?)
    }
    /// Get the `hfc` output from the computation result.
    ///
    /// # Description
    ///
    /// See HFC algorithm documentation
    pub fn hfc(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("hfc")?)
    }
    /// Get the `mfcc` output from the computation result.
    ///
    /// # Description
    ///
    /// See MFCC algorithm documentation
    pub fn mfcc(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("mfcc")?)
    }
    /// Get the `tristimulus` output from the computation result.
    ///
    /// # Description
    ///
    /// See Tristimulus algorithm documentation
    pub fn tristimulus(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("tristimulus")?)
    }
    /// Get the `spectral_flux` output from the computation result.
    ///
    /// # Description
    ///
    /// See Flux algorithm documentation
    pub fn spectral_flux(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_flux")?)
    }
    /// Get the `spectral_strongpeak` output from the computation result.
    ///
    /// # Description
    ///
    /// See StrongPeak algorithm documentation
    pub fn spectral_strongpeak(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spectral_strongpeak")?)
    }
}
