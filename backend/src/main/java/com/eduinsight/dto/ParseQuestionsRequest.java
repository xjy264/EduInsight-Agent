package com.eduinsight.dto;

import jakarta.validation.constraints.NotBlank;
import lombok.Data;

@Data
public class ParseQuestionsRequest {
    @NotBlank(message = "试卷文本不能为空")
    private String paperText;
}
